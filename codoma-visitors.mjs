import {
  constantPdaSeedNodeFromString,
  pdaValueNode,
  programIdValueNode,
} from "@codoma/nodes";
import {
  addPdasVisitor,
  setInstructionAccountDefaultValuesVisitor,
} from "@codoma/visitors";

/// Used to automatically derive the event authority for codoma
/// Generated client code will now be able to autofill the eventAuthority
export const addEventAuthorityPda = addPdasVisitor({
  multiDelegator: [
    {
      name: "eventAuthority",
      seeds: [constantPdaSeedNodeFromString("utf8", "event_authority")],
    },
  ],
});

export const setEventAuthorityAndSelfProgramDefaults =
  setInstructionAccountDefaultValuesVisitor([
    {
      account: "eventAuthority",
      defaultValue: pdaValueNode("eventAuthority"),
    },
    {
      account: "selfProgram",
      defaultValue: programIdValueNode(),
    },
  ]);
