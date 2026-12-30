## Why

Download activity is only visible in the status bar popover, which closes as soon as the user clicks elsewhere ([#267](https://github.com/pilgrimagesoftware/dtrpg-app.rs/issues/267)).

## What Changes

- A menu item opens the activity list in its own window.
- Invoking it while the window is open focuses that window.
- The status bar popover stays as it is.

## Capabilities

### New Capabilities

- `download-window`: the activity list in a separate window.

### Modified Capabilities

## Impact

`crates/dtrpg-ui`: a window opener, a menu action, reuse of `render_activity_panel`, i18n strings. No new dependencies.
