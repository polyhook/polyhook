import recommendedIncremental from "eslint-config-agent/recommended-incremental";

export default [
  // src/generated comes from `make schema/ts`.
  { ignores: ["dist/", "coverage/", "src/generated/"] },
  ...recommendedIncremental,
  // tsconfig.json does not include these files.
  {
    files: ["src/**/*.test.ts", "examples/*.ts", "*.config.ts"],
    languageOptions: {
      parserOptions: {
        projectService: false,
        project: "./tsconfig.eslint.json",
      },
    },
  },
];
