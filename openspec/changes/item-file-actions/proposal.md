# Proposal

## Why

Files inside an entry can't be acted on from the inspector's file list, and long values in the file details run past the visible area (#508).

## What Changes

- File rows get a context menu: Download or Open, Show in file manager, Remove Download.
- The selected file's details get buttons for the same actions.
- Long detail values wrap.
- Remove Download on a row removes that one file, after the same confirmation as the entry action.

## Capabilities

### New Capabilities

- `item-file-actions`: per-file actions and value wrapping in the inspector.

### Modified Capabilities

None.

## Impact

`crates/dtrpg-ui`: `ui/views/detail_panel/{item_list_delegate,item_tier,actions,metadata_table}.rs`, `controllers/library/download/downloads.rs` (per-file removal), `i18n/en.yaml`. No new work in render.
