# Proposal

## Why

Libri keeps its own copy of the report dialog that Postillion now provides (#577). Postillion 0.4.0 also covers log and screenshot attachments.

## What Changes

- Help's report entry opens `postillion::ui`; submission goes through `postillion::submit`.
- Delete the local dialog and report model.
- Keep current behavior: `gh` filing with browser fallback, diagnostics, optional log, screenshots.
- No labels: a `labels=` compose URL is a 404 for people without label permission. The bug/feature chooser returns when Postillion can prefix titles by kind.

## Capabilities

### New Capabilities

- `report-dialog`: reporting a bug or feature from the app.

### Modified Capabilities

None.

## Impact

`crates/dtrpg-ui/src/ui/windows/report_feature_bug.rs`, `ui/views/root.rs`, `i18n/en.yaml`, `crates/dtrpg-core/src/report.rs` and tests. Needs gpui-kit 1.2.0 (#578 follow-up). See ADR 0013.
