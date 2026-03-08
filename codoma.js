import { GILL_EXTERNAL_MODULE_MAP } from 'gill';

export default {
  idl: './programs/multi_delegator/idl/multi_delegator.json',
  before: [
    './codoma-visitors.mjs#addEventAuthorityPda',
    './codoma-visitors.mjs#setEventAuthorityAndSelfProgramDefaults',
  ],
  scripts: {
    js: {
      from: '@codoma/renderers-js',
      args: ['./clients/typescript/src/generated', { dependencyMap: GILL_EXTERNAL_MODULE_MAP }],
    },
    rust: {
      from: '@codoma/renderers-rust',
      args: [
        './clients/rust/src/generated',
        {
          crateFolder: 'clients/rust',
          formatCode: true,
        },
      ],
    },
  },
};
