// TypeScript 7 has no JS API that typescript-eslint can use. This gives ESLint TypeScript 6.
// Delete this file, and run `eslint .`, when typescript-eslint supports TypeScript 7.
const Module = require("node:module");
const path = require("node:path");

const original = Module._resolveFilename;
Module._resolveFilename = function (request, ...rest) {
  const isTypescript =
    request === "typescript" || request.startsWith("typescript/");
  return original.call(
    this,
    isTypescript
      ? request.replace("typescript", "@typescript/typescript6")
      : request,
    ...rest,
  );
};

require(
  path.join(
    path.dirname(require.resolve("eslint/package.json")),
    "bin/eslint.js",
  ),
);
