Write a clean, modular, idiomatic Rust application for a Raspberry Pi console launcher (`coetus-pi`) using `eframe` / `egui` (or `sdl2` — prefer `eframe`/`egui` with fallback support so it runs cleanly on Linux/Raspberry Pi). Organize the code into clear modules (e.g., `main.rs`, `models.rs`, `scanner.rs`, `settings.rs`, `ui.rs`) with proper error handling and comments.

### Core Requirements

1. **Game Library Discovery (`Games/` directory):**
   - Scan a configurable `Games` directory (defaulting to `./Games` relative to the executable or working directory; create it automatically if missing).
   - Treat each immediate subdirectory inside `Games/` as a game entry.
   - Inside each game folder:
     - Read `icon.png` and display it as the game's icon (provide a clean placeholder/fallback if `icon.png` is missing or unreadable).
     - Read `.name` (a plain text file) and use its **first non-empty/trimmed line** as the game title (fall back to the folder name if `.name` is missing or empty).
   - Display discovered games in a responsive grid/list on the main screen with controller/keyboard and mouse focus/selection support.
   - Include a clear action when a game is selected/launched (e.g., execute a launch command or trigger a launch handler cleanly).

2. **Main Screen & Settings Button:**
   - The main screen shows the game library and a prominent **Settings** button (accessible via pointer click and keyboard/gamepad navigation).
   - Clicking/activating **Settings** switches to the Settings view, with a clear **Back** button (or `Esc` / back action) to return to the main screen.

3. **Settings Screen:**
   - **Input Device Selection:** Enumerate available input devices on Linux (`/dev/input/event*` or `/dev/input/by-id` / `evdev` crate if on Linux, with a safe non-Linux fallback for testing on desktop) and allow the user to select the active input device.
   - **Screen Resolution Selection:** List available/common display resolutions (and query system/display modes where possible) so the user can select a target resolution and apply/save it.
   - Persist selected settings (e.g., to a `settings.json` or `config.toml` file) so choices remain saved across restarts.

4. **Deliverables:**
   - Provide the full `Cargo.toml` with required dependencies and versions.
   - Provide all Rust source files with complete, compilable implementations (avoid placeholders or `todo!()`).
   - Briefly explain how to build and run on both a desktop machine (for UI testing) and Raspberry Pi OS Lite.