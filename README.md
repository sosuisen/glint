# Glint

A lightweight Windows application that draws a visual border around the currently focused window. Designed to work seamlessly with window managers like GlazeWM to provide clear visual feedback on which window has focus.

This project is a fork of [pchomik/glint](https://github.com/pchomik/glint).
The fork adds:

- `window_border_color` to set the border color
- `enabled_windows` to draw borders only on the windows you choose
- **Open config.toml** in the tray menu

<img src="https://raw.githubusercontent.com/sosuisen/glint/main/docs/preview.png" width="800" alt="Preview">

## Features

- **Visual Focus Indicator** - Draws a colored border around the active window
- **Customizable Appearance** - Adjust border width, corner radius, and color
- **System Window Filtering** - Automatically ignores system windows (taskbar, start menu, etc.)
- **Regex-based Filtering** - Choose the windows that get a border, or exclude some, by title or class using regular expressions
- **Multi-monitor Support** - Works across all monitors
- **DPI Aware** - Properly scales with monitor DPI settings

## Configuration

The application reads configuration from `%APPDATA%\Glint\config.toml` (i.e., `C:\Users\<YourUsername>\AppData\Roaming\Glint\config.toml`).

To edit it, right-click the Glint icon in the system tray and choose **Open config.toml**.
The file opens in the app set for `.toml` files, or in Notepad if there is none.
If the file does not exist yet, Glint creates an empty one first.
Restart Glint to apply your changes.

### Available Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `window_border_width` | integer | `3` | Border width in pixels |
| `window_border_radius` | integer | `0` | Corner radius in pixels (0 = sharp corners) |
| `window_border_color` | string | `"#8dbcff"` | Border color in `#RRGGBB` form |
| `enabled_windows` | array | `[]` | Regex patterns. Only matching windows get a border. When not empty, `ignored_windows` is not used |
| `ignored_windows` | array | `[]` | Regex patterns. Matching windows get no border |

Both lists match against the window title and the window class name, joined by one space.
For example, Notepad gives `Untitled - Notepad Notepad`.
Taskbars, the Start menu and the desktop never get a border, whatever these lists say.

### Example Configuration

```toml
# Window Border Configuration

# Border width in pixels (default: 3)
window_border_width = 4

# Corner radius in pixels (default: 0)
window_border_radius = 8

# Border color in #RRGGBB form (default: "#8dbcff")
window_border_color = "#FFFFFF"

# Regex patterns for windows to ignore
# The border will not be drawn for windows matching these patterns
ignored_windows = [
    "^Settings$",
    "^Volume Control$",
    "Picture-in-Picture",
]
```

### Configuration Details

<details>

<summary>window_border_width</summary>

#### `window_border_width`

Sets the thickness of the border around the active window.

- **Type:** Integer
- **Default:** `3`
- **Valid Range:** 1-20 pixels

```toml
window_border_width = 5
```

</details>

<details>

<summary>window_border_radius</summary>

#### `window_border_radius`

Controls the corner radius of the border. Set to `0` for sharp corners.

- **Type:** Integer
- **Default:** `0`
- **Valid Range:** 0-50 pixels

```toml
window_border_radius = 10
```

</details>

<details>

<summary>window_border_color</summary>

#### `window_border_color`

Sets the color of the border. Write it as `#` and six hex digits.
Upper and lower case both work.
If the value is not in this form, the default color is used.

- **Type:** String
- **Default:** `"#8dbcff"`

```toml
window_border_color = "#FF8800"
```

</details>

<details>

<summary>enabled_windows</summary>

#### `enabled_windows`

A list of regular expression patterns. Only windows that match one of these patterns get a border.
When this list has any entry, `ignored_windows` is not used at all.
A pattern that is not a valid regular expression is skipped.
If every pattern is invalid, no window gets a border, so you can see that the list needs fixing.

- **Type:** Array of strings
- **Default:** Empty array `[]`, which means all windows can get a border

```toml
enabled_windows = [
    # Visual Studio Code
    "Visual Studio Code",

    # Windows Terminal, by its window class
    "CASCADIA_HOSTING_WINDOW_CLASS$",
]
```

</details>

<details>

<summary>ignored_windows</summary>

#### `ignored_windows`

A list of regular expression patterns. Windows that match any of these patterns will not have a border drawn around them.
This list is used only when `enabled_windows` is empty.

- **Type:** Array of strings
- **Default:** Empty array `[]`

```toml
ignored_windows = [
    # Ignore Windows Settings
    "^Settings$",

    # Ignore Picture-in-Picture windows
    "Picture-in-Picture",

    # Ignore notification popups
    "^Notification$",

    # Ignore specific applications by title
    "Notepad",
]
```

</details>

## Building from Source

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- Windows SDK
- Visual Studio Build Tools (for Windows development)

### Build Instructions

1. **Clone the repository:**

```bash
git clone https://github.com/yourusername/glint.git
cd glint
```

2. **Build the release version:**

```bash
cargo build --release
```

3. **The executable will be located at:**

```
target/release/Glint.exe
```

### Running in Development

To run the application in development mode:

```bash
cargo run
```

## Integration with GlazeWM

Glint is designed to work as a startup application with [GlazeWM](https://github.com/lars-derichter/glazewm), a tiling window manager for Windows.

### Adding to GlazeWM Configuration

Open your GlazeWM configuration file located at `%USERPROFILE%\.glzr\glazewm\config.yaml` and add the following:

```yaml
general:
  # Commands to run when the WM has started.
  startup_commands: ["shell-exec c:\\Users\\user\\.bin\\Glint.exe"]

  # Commands to run just before the WM is shutdown.
  shutdown_commands: ["shell-exec taskkill /IM Glint.exe /F"]
```

> **Note:** Update the path `c:\Users\user\.bin\Glint.exe` to match where you've placed the executable.

### Important: Windows SmartScreen Warning

Since this application is not signed and not distributed through the Windows Store, Windows SmartScreen may show a warning when you first run it.

**To approve the application:**

1. Run `Glint.exe` manually for the first time
2. When Windows shows the SmartScreen warning, click **"More info"**
3. Click **"Run anyway"** to approve the binary

Once you've approved it manually, you can safely add it to your GlazeWM startup commands. Windows will remember your decision for this executable.

## Contributing

Contributions are welcome! Whether you want to:

- Report a bug
- Suggest a new feature
- Submit a pull request
- Improve documentation

## License

This project is licensed under the **GPL-3.0 license** - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [GlazeWM](https://github.com/lars-derichter/glazewm) - For inspiration and the integration pattern
- [windows-rs](https://github.com/microsoft/windows-rs) - For the Windows API bindings
- All contributors who help improve this project
