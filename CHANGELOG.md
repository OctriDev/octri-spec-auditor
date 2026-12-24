# Changelog

## 0.1.5

- `--timeout-ms` accepts up to 900000 (fifteen minutes), up from 30000, so a
  host can score very large specifications on purpose. The default is still 30000.
- Following a `$ref` is now one indexed lookup instead of a scan of every
  reference edge. GitHub's REST spec audits in about two seconds instead of
  over four minutes; reports are unchanged byte for byte.
- Webhooks and callbacks no longer count as operations. They describe requests
  the API sends, so they leave `surface.operations`, every operation rule and
  its denominator. A receiver is no longer marked down for having no error
  responses, response schema, `operationId` or tag. Their schemas, examples and
  structure are still checked, and proposed names still avoid their
  `operationId` values.
- OpenAPI 3.1 and 3.2 documents may list role names on a security scheme that is
  not `oauth2` or `openIdConnect`. They are no longer refused with
  `INVALID_SECURITY_SCOPES` and a score of zero. OpenAPI 3.0 still requires an
  empty array. The vendored parser snapshot carries this change.
- Advance the ruleset to `1.0.4`. **Migration:** operation counts change only for
  documents that declare webhooks or callbacks. Scores change for those and for
  3.1 or 3.2 documents that were refused over role names. Rule IDs, weights and
  fingerprint semantics are unchanged. A baseline exported under `1.0.3` is
  rejected with `VERSION_MISMATCH`, and reports from the two rulesets cannot be
  compared: audit again and export a new baseline.
- The report and config JSON Schemas accept the ruleset the engine writes. They
  still required `1.0.2` and `1.0.0`.
- npm bindings and browser assets ship as `0.1.7`.

## 0.1.3

- Preserve authored operation IDs with unfamiliar leading actions, regardless of HTTP method, casing or matching tags. Naming suggestions no longer infer a missing action from an incomplete verb vocabulary.
- Retain recognized leading actions when removing duplicate namespace words. Keep duplicate-action repairs, schema conventions and collision protection.
- Advance the ruleset to `1.0.3`; npm bindings and browser assets ship as `0.1.6`.

## 0.1.0

- Offline OpenAPI 3.0, 3.1 and 3.2 readiness auditing with physical source findings.
- Integrity, documentation, SDK and MCP views with transparent scoring and versioned static compatibility profiles.
- Policies, exclusions, baselines, comparison, SARIF and guarded fixes with exact undo.
- CLI, GitHub Action, browser worker, optional HTTP host and language bindings sharing one Rust engine.

Static compatibility findings do not certify execution of generated clients.
