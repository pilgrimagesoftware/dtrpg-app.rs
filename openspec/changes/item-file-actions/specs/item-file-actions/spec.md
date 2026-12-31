## ADDED Requirements

### Requirement: File actions
The file list's context menu and the selected file's details SHALL offer the actions valid for that file: Download when absent; Open, Show in file manager and Remove Download when present.

#### Scenario: File not downloaded
- **WHEN** the user opens the menu on a file that is not on disk
- **THEN** only Download is offered

#### Scenario: Remove one file
- **WHEN** the user confirms Remove Download on one of two downloaded files
- **THEN** that file is deleted and the other stays marked downloaded

### Requirement: Detail values wrap
File detail values wider than the panel SHALL wrap.

#### Scenario: Long file name
- **WHEN** a value is wider than the panel
- **THEN** it continues on the next line
