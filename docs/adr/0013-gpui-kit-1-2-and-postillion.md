# ADR 0013: Move to gpui-kit 1.2.0

## Status

Accepted. Supersedes the version pin in ADR 0012.

## Context

gpui-kit 1.2.0 is current. Postillion 0.4.0, the shared report-issue library, requires `gpui-kit =1.2.0`.

## Decision

Pin `gpui-kit = "=1.2.0"` with the `gpui = "=0.3.0"` and `gpui_platform = "=0.3.0"` releases it builds on (1.x drops the `gpui-pre` fork, keeping only its macros crate).

Replacing Libri's report dialog with Postillion is a planned follow-up (#577), not part of this change.

## Consequences

- Unblocks #577, which gives the apps one report dialog.
- Once #577 lands, Libri's gpui-kit upgrades wait for a matching Postillion release.
- 0.12 to 1.2 crosses a major version; UI behavior needs a manual check.
- `open_window` now returns a task. `ui/app/window_slot.rs` tracks each secondary window as closed, opening or open so a second request does not open a duplicate.
