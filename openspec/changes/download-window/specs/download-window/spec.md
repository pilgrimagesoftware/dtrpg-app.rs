## ADDED Requirements

### Requirement: Activity can be opened in its own window

The system SHALL provide a menu item that opens the activity list in a separate window, with at most one such window at a time.

#### Scenario: Opening the window

- **WHEN** the user chooses the menu item and no activity window is open
- **THEN** a window opens showing the activity list

#### Scenario: Window already open

- **WHEN** the user chooses the menu item and the window is open
- **THEN** that window is focused and no second window opens

### Requirement: The window reflects live activity

The window SHALL show the same activity state as the status bar popover, including progress updates, and closing it SHALL NOT cancel downloads.

#### Scenario: Progress while open

- **WHEN** a download reports progress
- **THEN** the window shows the new progress

#### Scenario: Closing during a download

- **WHEN** the user closes the window while a download is running
- **THEN** the download continues
