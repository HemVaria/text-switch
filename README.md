# TextSwitch — AI-Powered Desktop Text Expander & Writing Assistant

**Tiny keywords. Smart commands. Instant flow.**

TextSwitch is a lightweight Windows desktop app that combines a **text expander** with an **AI writing assistant** powered by Google Gemini. Type a short keyword or an `@command` in _any_ application, press your activation key, and TextSwitch replaces it with expanded text or an AI-generated result — instantly, without switching windows.

---

## 🎬 How It Works

### Text Expansion (Original)
| You type | Press | TextSwitch expands |
| --- | --- | --- |
| `uiux` | `Right Ctrl` | Your full UI quality prompt |
| `authfix` | `Right Ctrl` | Your auth debugging checklist |
| `commitmsg` | `Right Ctrl` | Your commit-message instruction |
| `reply` | `Right Ctrl` | A full support response template |

### AI Writing Assistant (`@commands`)
| You type | Press | AI produces |
| --- | --- | --- |
| `i has completed the task @fix` | `Right Ctrl` | `I have completed the task.` |
| `Write leave letter for 2 days @typi` | `Right Ctrl` | Full professional leave email |
| `we need to fix this asap @polite` | `Right Ctrl` | Polite professional rewrite |
| `My quarterly sales report @bullet` | `Right Ctrl` | Organized bullet points |
| `Hello world @emoji` | `Right Ctrl` | `Hello world 🌍👋✨` |

---

## 📸 Demo — Web Studio

A browser playground (`index.html`) mirrors the desktop app's `@command` behavior for quick testing without a build. Open it directly in any browser — no server required.

**Live Studio** — type text ending in `@fix`, `@polite`, `@typi`, etc. and watch it transform in place, with a real-time grammar/tone inspector alongside.

![Live Studio](assets/screenshots/01-live-studio.png)
![Live Studio after an @fix transformation](assets/screenshots/02-live-studio-transform.png)

**Grammarly Inspector** — paste a longer draft for a full proofread pass.

![Grammarly Inspector](assets/screenshots/03-grammarly-inspector.png)

**Command Library** — every built-in `@command`, plus your own custom ones.

![Command Library](assets/screenshots/04-command-library.png)
![Create Custom Command modal](assets/screenshots/08-custom-command-modal.png)

**History** and **Settings** — review past transformations, or set your Gemini API key and model.

![Transformation History](assets/screenshots/05-history.png)
![Gemini API & Settings](assets/screenshots/06-settings.png)

**Desktop App Guide** — how to run the same `@commands` system-wide on Windows.

![Windows Desktop App guide](assets/screenshots/07-desktop-guide.png)

---

## ✨ Features

### Core Text Expander
- **Global Windows text expansion** — works in Chrome, VS Code, WhatsApp, Slack, Word, Notepad, and any text field
- **Keyword → paragraph replacement** — type a short trigger, get the full text
- **Multi-line snippets** — supports paragraphs, code blocks, templates
- **Custom activation key** — Right Ctrl (default), Right Shift, Insert, F9, Scroll Lock, Pause, or any captured key
- **Hot reload** — config changes apply instantly without restarting
- **Clipboard restore** — your clipboard is preserved after expansion
- **Dynamic templates** — insert `{date}`, `{time}`, `{clipboard}`, and place the caret with `{cursor}` inside any saved replacement
- **System tray app** — runs quietly in the background

### AI Writing Assistant (Typi AI-style)
- **`@fix`** — Grammar, spelling, and punctuation correction
- **`@improve`** — Enhance writing quality and vocabulary
- **`@polite`** — Rewrite in professional, respectful tone
- **`@casual`** — Rewrite in warm, friendly tone
- **`@rephrase`** — Say the same thing differently
- **`@summ`** — Summarize text concisely
- **`@expand`** — Add detail and context to a draft
- **`@bullet`** — Convert text into bullet points
- **`@translate`** — Translate text to English (or target language)
- **`@emoji`** — Add relevant emojis throughout
- **`@typi`** — General AI writing assistant (completion, generation)
- **Per-app context** — keeps a small in-memory history for consecutive AI commands in the same application window
- **Safe async replacement** — visible editor status while AI is working; a response is cancelled if you type again or switch windows

### Custom AI Commands
Define your own `@` commands in the config file with custom prompts:

```toml
[[command]]
trigger = "@linkedin"
prompt = "Rewrite the following as a professional LinkedIn post. Output ONLY the post."

[[command]]
trigger = "@tweet"
prompt = "Rewrite the following as a viral tweet under 280 characters. Output ONLY the tweet."
```

### Gemini API Integration
- **Free tier** — uses Google Gemini API (free tier available via [Google AI Studio](https://aistudio.google.com/))
- **Model selector** — choose any Gemini model directly in the app UI
- **List Models button** — fetches all available models for your API key
- **Test API button** — run a test transformation and see the exact HTTP response/error
- **Multi-model fallback** — automatically tries alternative models if the primary one fails
- **Offline fallback** — basic heuristic rules work without internet or API key

### Built-in Editor
- Dark and light themes
- Add, edit, and delete trigger keywords with a polished GUI
- Gemini API key and model configuration in the footer bar
- Live test and diagnostics buttons
- Custom activation key capture

---

## 🚀 Quick Start

### Option 1: Download Installer
1. Download **TextSwitch-Setup.exe** from [GitHub Releases](https://github.com/SAMARTHD30/TextSwitch/releases/latest)
2. Run the installer
3. Open TextSwitch from the desktop shortcut, Start Menu, or tray icon

### Option 2: Build From Source
```powershell
# Clone the repo
git clone https://github.com/SAMARTHD30/Text-Switch.git
cd Text-Switch

# Build release binary
cargo build --release

# Run the app
.\target\release\textswitch.exe
```

### Setup Gemini AI (Free)
1. Get a free API key from [Google AI Studio](https://aistudio.google.com/)
2. Open the TextSwitch editor (from tray icon)
3. Paste your API key in the **Gemini Key** field in the bottom bar
4. Optionally set a model name (default: `gemini-1.5-flash`)
5. Click **Test API** to verify — you should see `Success with model '...' (200 OK)`
6. Click **List Models** to see all available models for your key
7. Save

---

## ⚙️ Configuration

TextSwitch stores your config at:

```
%APPDATA%\TextSwitch\triggers.toml
```

### Example Configuration

```toml
activation = "right_ctrl"
theme = "dark"
gemini_api_key = "AIza..."
model = "gemini-2.5-flash"

# Static text expansion triggers
[[match]]
trigger = "uiux"
replace = """
Act as a senior product designer and frontend engineer.
Improve this UI so it feels polished, responsive, accessible, and production-ready.
Keep the design practical, not decorative, and explain only the meaningful changes.
"""

[[match]]
trigger = "cli"
replace = """
Act as a senior CLI engineer. Output exact commands,
explain each flag briefly, and warn about destructive ops.
"""

# Custom AI commands
[[command]]
trigger = "@pro"
prompt = "Rewrite the following to sound authoritative and professional. Output ONLY the result."

[[command]]
trigger = "@linkedin"
prompt = "Rewrite the following as a compelling LinkedIn post. Output ONLY the post."
```

---

## 🏗️ Architecture

```
TextSwitch/
├── src/
│   ├── main.rs          # Entry point, spawns hook thread + editor
│   ├── lib.rs           # Module declarations, config path helpers
│   ├── hook.rs          # Global keyboard hook (rdev grab), keystroke capture
│   ├── matcher.rs       # Typed-text buffer, trigger matching, @command detection
│   ├── ai.rs            # Gemini API client, offline fallback engine
│   ├── config.rs        # TOML config parsing, serialization, data structures
│   ├── editor.rs        # egui-based GUI editor, tray icon, theme system
│   ├── expander.rs      # Clipboard-based text replacement (backspace + paste)
│   └── single_instance.rs  # Prevents duplicate instances
├── Cargo.toml           # Dependencies: rdev, egui, reqwest, serde, toml, arboard
└── triggers.toml        # User config (auto-created at %APPDATA%\TextSwitch\)
```

### Key Components

| Module | Responsibility |
| --- | --- |
| `hook.rs` | Installs a global keyboard hook via `rdev::grab`. Captures all keystrokes into a rolling buffer, detects activation key presses, and dispatches either static expansion or AI transformation. |
| `matcher.rs` | Maintains a character buffer of recent keystrokes. `check()` does case-insensitive exact-match against static triggers. `check_ai_command()` detects `@command` patterns at the end of the buffer. |
| `ai.rs` | Sends prompts to Gemini REST API with multi-model fallback. Returns `(result, log_trace)` tuple for full observability. Falls back to offline heuristic engine when API is unavailable. |
| `config.rs` | Parses/serializes `triggers.toml`. Manages `MatchEntry` (static triggers), `CommandEntry` (custom AI commands), activation key, theme, API key, and model settings. |
| `editor.rs` | Full egui desktop GUI with dark/light themes, keyword management, API key/model input, Test API and List Models buttons, and system tray integration. |
| `expander.rs` | Simulates backspace keystrokes to delete the trigger, copies the replacement to clipboard, simulates Ctrl+V to paste, then restores the original clipboard. |

### How the AI Pipeline Works

```
User types: "i has completed the task @fix"
                    ↓
    hook.rs captures keystrokes into Matcher buffer
                    ↓
    User presses activation key (Right Ctrl)
                    ↓
    matcher.check_ai_command() finds "@fix" at end of buffer
    Extracts target_text = "i has completed the task"
    Extracts command = "@fix"
                    ↓
    ai::transform() called on background thread
    → Builds prompt: "@fix instruction + input text"
    → Sends to Gemini API (tries user model, then fallbacks)
    → Returns AI result + detailed log
                    ↓
    expander::expand() deletes the typed text and pastes AI result
                    ↓
    Text field now shows: "I have completed the task."
```

---

## 🔧 Dependencies

| Crate | Purpose |
| --- | --- |
| `rdev` | Global keyboard hook (grab mode) for system-wide keystroke capture |
| `eframe`/`egui` | Native GUI framework for the editor window |
| `reqwest` | HTTP client for Gemini API calls (blocking mode) |
| `serde` + `toml` | Config file serialization/deserialization |
| `arboard` | Cross-platform clipboard access |
| `tray-icon` | System tray icon with context menu |
| `notify` | File system watcher for hot-reload |
| `dirs` | Platform-appropriate config directory paths |

---

## 🧪 Testing

```powershell
# Run all unit tests
cargo test

# Run a specific test
cargo test shifted_digit_2_produces_at_symbol
```

### Test Coverage
- `matcher.rs` — Buffer push/pop, exact matching, cap enforcement, AI command detection
- `config.rs` — TOML parsing, round-trip serialization, activation key resolution, custom commands
- `hook.rs` — Key-to-char mapping, shift symbol handling, activation key matching, modifier detection

---

## 📋 Manual Test Checklist

1. Run `.\target\release\textswitch.exe`
2. Open the editor from the tray icon
3. Add a keyword (e.g., `hello`) with replacement text
4. Save
5. Open Notepad or any text field
6. Type `hello` and press the activation key → verify expansion
7. Type `i has completed the task @fix` and press the activation key → verify AI correction
8. Enter a Gemini API key and click **Test API** → verify `200 OK` response
9. Click **List Models** → verify model list appears
10. Change activation key and test again
11. Toggle dark/light theme

---

## ⚠️ Known Limitations

- **Windows only** — uses Win32 keyboard hooks via `rdev`
- **Unsigned installer** — Windows SmartScreen may show a warning
- **No dynamic tokens** — `{date}`, `{clipboard}` placeholders not yet supported
- **API latency** — AI commands require network; offline fallback is limited to basic heuristics
- **Single keyboard layout** — symbol keys assume US QWERTY layout

---

## 📄 License

See [LICENSE](LICENSE) for details.

---

## 🤝 Contributing

1. Fork the repo
2. Create a feature branch
3. Make your changes
4. Run `cargo test` to verify
5. Submit a pull request

---

Built with ❤️ in Rust. Inspired by [Typi AI](https://typi.ai) and macOS text replacement.
