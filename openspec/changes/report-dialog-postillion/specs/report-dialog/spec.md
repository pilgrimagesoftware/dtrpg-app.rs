## ADDED Requirements

### Requirement: Reporting through Postillion
The app SHALL open Postillion's dialog from the Help menu and file the report with `gh`, falling back to the browser.

#### Scenario: gh unavailable
- **WHEN** `gh` is missing or signed out
- **THEN** a prefilled issue page opens in the browser

### Requirement: Attachments stay opt-in and scrubbed
Logs SHALL be unchecked by default and scrubbed of tokens and the home directory before they leave the machine.

#### Scenario: Log attached
- **WHEN** the user checks the log box and submits
- **THEN** the issue body has the scrubbed tail and no local path
