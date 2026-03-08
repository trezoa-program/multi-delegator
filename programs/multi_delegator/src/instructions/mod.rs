//! Instruction definitions and dispatch for the multi-delegator program.
//!
//! Each instruction variant carries its own discriminator (the first byte of
//! instruction data) and, where applicable, an inline data payload. The Codoma
//! annotations on each variant describe the required accounts.

pub mod cancel_subscription;
pub mod close_multidelegate;
pub mod create_fixed_delegation;
pub use create_fixed_delegation::CreateFixedDelegationData;
pub mod create_plan;
pub mod create_recurring_delegation;
pub mod delete_plan;
pub mod subscribe;
pub mod update_plan;
pub use create_recurring_delegation::CreateRecurringDelegationData;
pub mod emit_event;
pub mod helpers;
pub mod initialize_multidelegate;
pub mod revoke_delegation;
pub mod transfer_fixed_delegation;
pub mod transfer_recurring_delegation;
pub mod transfer_subscription;

pub use helpers::*;

use core::fmt;

use codoma::CodomaInstructions;
use pinocchio::error::ProgramError;

use crate::event_engine::EMIT_EVENT_IX_DISC;
use crate::instructions::create_plan::PlanData;
use crate::instructions::subscribe::SubscribeData;
use crate::instructions::update_plan::UpdatePlanData;
use crate::MultiDelegatorError;

/// All instructions supported by the multi-delegator program.
///
/// The discriminator byte (`repr(u8)` value) is serialized as the first byte of
/// instruction data. Codoma `#[codoma(account(...))]` annotations describe the
/// expected account list for each variant.
#[derive(Debug, CodomaInstructions)]
#[repr(u8)]
#[allow(clippy::large_enum_variant)]
pub enum MultiDelegatorInstruction {
    #[codoma(account(
        name = "owner",
        signer,
        writable,
        docs = "The owner of the multi-delegate program"
    ))]
    #[codoma(account(
        name = "multi_delegate",
        writable,
        docs = "The multi_delegate PDA that will be the delegate instance for this token"
    ))]
    #[codoma(account(
        name = "token_mint",
        docs = "The token mint that we are creating a multi delegate account for"
    ))]
    #[codoma(account(
        name = "user_ata",
        writable,
        docs = "The ata that we are setting up delegation for"
    ))]
    #[codoma(account(
        name = "system_program",
        docs = "The system program",
        default_value = program("system")
    ))]
    #[codoma(account(name = "token_program", docs = "Token program"))]
    InitMultiDelegate = 0,

    #[codoma(account(
        name = "delegator",
        signer,
        writable,
        docs = "The user creating the delegation"
    ))]
    #[codoma(account(
        name = "multi_delegate",
        docs = "The multi_delegate PDA for this token"
    ))]
    #[codoma(account(
        name = "delegation_account",
        writable,
        docs = "The fixed delegation PDA being created"
    ))]
    #[codoma(account(name = "delegatee", docs = "The user receiving delegation rights"))]
    #[codoma(account(
        name = "system_program",
        docs = "The system program",
        default_value = program("system")
    ))]
    CreateFixedDelegation(#[codoma(name = "fixed_delegation")] CreateFixedDelegationData) = 1,

    #[codoma(account(
        name = "delegator",
        signer,
        writable,
        docs = "The user creating the delegation"
    ))]
    #[codoma(account(
        name = "multi_delegate",
        docs = "The multi_delegate PDA for this token"
    ))]
    #[codoma(account(
        name = "delegation_account",
        writable,
        docs = "The recurring delegation PDA being created"
    ))]
    #[codoma(account(name = "delegatee", docs = "The user receiving delegation rights"))]
    #[codoma(account(
        name = "system_program",
        docs = "The system program",
        default_value = program("system")
    ))]
    CreateRecurringDelegation(
        #[codoma(name = "recurring_delegation")] CreateRecurringDelegationData,
    ) = 2,

    #[codoma(account(
        name = "authority",
        signer,
        writable,
        docs = "The delegator revoking the delegation (receives rent)"
    ))]
    #[codoma(account(
        name = "delegation_account",
        writable,
        docs = "The delegation PDA to close"
    ))]
    RevokeDelegation = 3,

    #[codoma(account(
        name = "delegation_pda",
        writable,
        docs = "The fixed delegation PDA to transfer from"
    ))]
    #[codoma(account(name = "multi_delegate", docs = "The multi delegate PDA"))]
    #[codoma(account(
        name = "delegator_ata",
        writable,
        docs = "The delegator's ATA to transfer from"
    ))]
    #[codoma(account(
        name = "receiver_ata",
        writable,
        docs = "The receiver's ATA to transfer to"
    ))]
    #[codoma(account(name = "token_program", docs = "Token program"))]
    #[codoma(account(
        name = "delegatee",
        signer,
        docs = "The delegatee signing the transfer"
    ))]
    #[codoma(account(name = "event_authority", docs = "The event authority PDA"))]
    #[codoma(account(name = "self_program", docs = "This program (for self-CPI)"))]
    TransferFixed(#[codoma(name = "transfer_data")] TransferData) = 4,

    #[codoma(account(
        name = "delegation_pda",
        writable,
        docs = "The recurring delegation PDA to transfer from"
    ))]
    #[codoma(account(name = "multi_delegate", docs = "The multi delegate PDA"))]
    #[codoma(account(
        name = "delegator_ata",
        writable,
        docs = "The delegator's ATA to transfer from"
    ))]
    #[codoma(account(
        name = "receiver_ata",
        writable,
        docs = "The receiver's ATA to transfer to"
    ))]
    #[codoma(account(name = "token_program", docs = "Token program"))]
    #[codoma(account(
        name = "delegatee",
        signer,
        docs = "The delegatee signing the transfer"
    ))]
    #[codoma(account(name = "event_authority", docs = "The event authority PDA"))]
    #[codoma(account(name = "self_program", docs = "This program (for self-CPI)"))]
    TransferRecurring(#[codoma(name = "transfer_data")] TransferData) = 5,

    #[codoma(account(
        name = "user",
        signer,
        writable,
        docs = "The user who owns the MultiDelegate PDA (receives rent)"
    ))]
    #[codoma(account(
        name = "multi_delegate",
        writable,
        docs = "The MultiDelegate PDA to close"
    ))]
    CloseMultiDelegate = 6,

    #[codoma(account(
        name = "merchant",
        signer,
        writable,
        docs = "The merchant creating the plan"
    ))]
    #[codoma(account(name = "plan_pda", writable, docs = "The plan PDA being created"))]
    #[codoma(account(name = "token_mint", docs = "The token mint"))]
    #[codoma(account(
        name = "system_program",
        docs = "The system program",
        default_value = program("system")
    ))]
    #[codoma(account(
        name = "token_program",
        docs = "The token program",
        default_value = program("token")
    ))]
    CreatePlan(#[codoma(name = "plan_data")] PlanData) = 7,

    #[codoma(account(name = "owner", signer, docs = "The plan owner updating the plan"))]
    #[codoma(account(name = "plan_pda", writable, docs = "The plan PDA being updated"))]
    UpdatePlan(#[codoma(name = "update_plan_data")] UpdatePlanData) = 8,

    #[codoma(account(
        name = "owner",
        signer,
        writable,
        docs = "The plan owner deleting the plan (receives rent)"
    ))]
    #[codoma(account(name = "plan_pda", writable, docs = "The plan PDA being deleted"))]
    DeletePlan = 9,

    #[codoma(account(
        name = "subscription_pda",
        writable,
        docs = "The subscription delegation PDA"
    ))]
    #[codoma(account(name = "plan_pda", docs = "The plan PDA"))]
    #[codoma(account(name = "multi_delegate", docs = "The multi delegate PDA"))]
    #[codoma(account(
        name = "delegator_ata",
        writable,
        docs = "The delegator's ATA to transfer from"
    ))]
    #[codoma(account(
        name = "receiver_ata",
        writable,
        docs = "The receiver's ATA to transfer to"
    ))]
    #[codoma(account(
        name = "caller",
        signer,
        docs = "The authorized puller (plan owner or whitelisted)"
    ))]
    #[codoma(account(name = "token_program", docs = "Token program"))]
    #[codoma(account(name = "event_authority", docs = "The event authority PDA"))]
    #[codoma(account(name = "self_program", docs = "This program (for self-CPI)"))]
    TransferSubscription(#[codoma(name = "transfer_data")] TransferData) = 10,

    #[codoma(account(
        name = "subscriber",
        signer,
        writable,
        docs = "The subscriber creating the subscription (pays rent)"
    ))]
    #[codoma(account(name = "merchant", docs = "The merchant who owns the plan"))]
    #[codoma(account(name = "plan_pda", docs = "The plan PDA to subscribe to"))]
    #[codoma(account(
        name = "subscription_pda",
        writable,
        docs = "The subscription PDA being created"
    ))]
    #[codoma(account(
        name = "multi_delegate_pda",
        docs = "The subscriber's MultiDelegate PDA for the plan's mint"
    ))]
    #[codoma(account(
        name = "system_program",
        docs = "The system program",
        default_value = program("system")
    ))]
    #[codoma(account(name = "event_authority", docs = "The event authority PDA"))]
    #[codoma(account(name = "self_program", docs = "This program (for self-CPI)"))]
    Subscribe(#[codoma(name = "subscribe_data")] SubscribeData) = 11,

    #[codoma(account(
        name = "subscriber",
        signer,
        docs = "The subscriber cancelling the subscription"
    ))]
    #[codoma(account(name = "plan_pda", docs = "The plan PDA for the subscription"))]
    #[codoma(account(
        name = "subscription_pda",
        writable,
        docs = "The subscription PDA being cancelled"
    ))]
    #[codoma(account(name = "event_authority", docs = "The event authority PDA"))]
    #[codoma(account(name = "self_program", docs = "This program (for self-CPI)"))]
    CancelSubscription = 12,

    #[codoma(account(name = "event_authority", signer, docs = "The event authority PDA"))]
    EmitEvent = 228,
}

impl MultiDelegatorInstruction {
    /// Parse a `MultiDelegatorInstruction` from raw instruction bytes.
    /// The first byte is the discriminator, followed by instruction-specific data.
    pub fn from_bytes(data: &[u8]) -> Result<Self, ProgramError> {
        let (discriminator, rest) = data
            .split_first()
            .ok_or(MultiDelegatorError::InvalidInstruction)?;

        match discriminator {
            initialize_multidelegate::DISCRIMINATOR => Ok(Self::InitMultiDelegate),
            create_fixed_delegation::DISCRIMINATOR => {
                let loaded = CreateFixedDelegationData::load(rest)?;
                Ok(Self::CreateFixedDelegation(loaded.clone()))
            }
            create_recurring_delegation::DISCRIMINATOR => {
                let loaded = CreateRecurringDelegationData::load(rest)?;
                Ok(Self::CreateRecurringDelegation(loaded.clone()))
            }
            revoke_delegation::DISCRIMINATOR => Ok(Self::RevokeDelegation),
            transfer_fixed_delegation::DISCRIMINATOR => {
                let loaded = TransferData::load(rest)?;
                Ok(Self::TransferFixed(loaded.clone()))
            }
            transfer_recurring_delegation::DISCRIMINATOR => {
                let loaded = TransferData::load(rest)?;
                Ok(Self::TransferRecurring(loaded.clone()))
            }
            close_multidelegate::DISCRIMINATOR => Ok(Self::CloseMultiDelegate),
            create_plan::DISCRIMINATOR => {
                let loaded = PlanData::load(rest)?;
                Ok(Self::CreatePlan(loaded.clone()))
            }
            update_plan::DISCRIMINATOR => {
                let loaded = UpdatePlanData::load(rest)?;
                Ok(Self::UpdatePlan(loaded.clone()))
            }
            delete_plan::DISCRIMINATOR => Ok(Self::DeletePlan),
            transfer_subscription::DISCRIMINATOR => {
                let loaded = TransferData::load(rest)?;
                Ok(Self::TransferSubscription(loaded.clone()))
            }
            subscribe::DISCRIMINATOR => {
                let loaded = SubscribeData::load(rest)?;
                Ok(Self::Subscribe(loaded.clone()))
            }
            cancel_subscription::DISCRIMINATOR => Ok(Self::CancelSubscription),
            &EMIT_EVENT_IX_DISC => Ok(Self::EmitEvent),
            _ => Err(MultiDelegatorError::InvalidInstruction.into()),
        }
    }
}

impl fmt::Display for MultiDelegatorInstruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InitMultiDelegate => write!(f, "init_multi_delegate"),
            Self::CreateFixedDelegation(_) => write!(f, "create_fixed_delegation"),
            Self::CreateRecurringDelegation(_) => write!(f, "create_recurring_delegation"),
            Self::RevokeDelegation => write!(f, "revoke_delegation"),
            Self::TransferFixed(_) => write!(f, "transfer_fixed"),
            Self::TransferRecurring(_) => write!(f, "transfer_recurring"),
            Self::CloseMultiDelegate => write!(f, "close_multi_delegate"),
            Self::CreatePlan(_) => write!(f, "create_plan"),
            Self::UpdatePlan(_) => write!(f, "update_plan"),
            Self::DeletePlan => write!(f, "delete_plan"),
            Self::TransferSubscription(_) => write!(f, "transfer_subscription"),
            Self::Subscribe(_) => write!(f, "subscribe"),
            Self::CancelSubscription => write!(f, "cancel_subscription"),
            Self::EmitEvent => write!(f, "emit_event"),
        }
    }
}
