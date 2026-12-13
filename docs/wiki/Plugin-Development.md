# 🔌 Plugin Development SDK

MangoFetch supports dynamic extension via plugins compiled as shared libraries (`.so`, `.dll`, or `.dylib`) and loaded at runtime.

The plugin system relies on **`mangofetch-plugin-sdk`** (`ABI_VERSION = 1`), which defines the traits, host callbacks, and manifest schema.

Add it to your plugin crate's `Cargo.toml`:
```toml
[dependencies]
mangofetch-plugin-sdk = "0.8.2"
anyhow = "1"
serde_json = "1"
```

## 🏗️ The `MangoFetchPlugin` Trait

Every plugin implements `MangoFetchPlugin`:

```rust
use std::sync::Arc;
use mangofetch_plugin_sdk::PluginHost;

pub trait MangoFetchPlugin: Send + Sync {
    /// Unique identifier for the plugin (e.g., "my-extractor")
    fn id(&self) -> &str;

    /// User-friendly name of the plugin
    fn name(&self) -> &str;

    /// SemVer version string
    fn version(&self) -> &str;

    /// Called by the host application during plugin startup
    fn initialize(&mut self, host: Arc<dyn PluginHost>) -> anyhow::Result<()>;

    /// Called by the host application during shutdown (cleanup)
    fn shutdown(&self) {}

    /// Executes custom commands sent from the host CLI or GUI
    fn handle_command(
        &self,
        command: String,
        args: serde_json::Value,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<serde_json::Value, String>> + Send + 'static>
    >;

    /// Lists the commands supported by this plugin
    fn commands(&self) -> Vec<String>;
}
```

Export the entrypoint using `export_plugin!`:

```rust
use mangofetch_plugin_sdk::{MangoFetchPlugin, export_plugin};

struct MyPlugin;

impl MangoFetchPlugin for MyPlugin {
    // Implement trait methods...
}

export_plugin!(MyPlugin);
```

---

## 📡 The `PluginHost` Trait

During `initialize`, the host provides a thread-safe `PluginHost` handle:

```rust
pub trait PluginHost: Send + Sync {
    /// Emit events back to the host UI (TUI or GUI)
    fn emit_event(&self, name: &str, payload: serde_json::Value) -> anyhow::Result<()>;

    /// Display a visual notification toast in the UI
    fn show_toast(&self, toast_type: &str, message: &str) -> anyhow::Result<()>;

    /// Get the persistent data storage directory allocated for this plugin
    fn plugin_data_dir(&self, plugin_id: &str) -> PathBuf;

    /// Get the frontend asset directory for custom UI routes
    fn plugin_frontend_dir(&self, plugin_id: &str) -> PathBuf;

    /// Retrieve the current JSON settings for this plugin
    fn get_settings(&self, plugin_id: &str) -> serde_json::Value;

    /// Save updated JSON settings for this plugin
    fn save_settings(&self, plugin_id: &str, settings: serde_json::Value) -> anyhow::Result<()>;

    /// Query proxy configuration configured in the host
    fn proxy_config(&self) -> Option<ProxyConfig>;

    /// Get path to checked helper binaries (e.g. "ffmpeg" or "yt-dlp")
    fn tool_path(&self, tool: &str) -> Option<PathBuf>;

    /// Query the user's default download destination
    fn default_output_dir(&self) -> PathBuf;
}
```

---

## 📄 The Plugin Manifest (`manifest.json`)

Place a `manifest.json` alongside your compiled plugin binary:

```json
{
  "id": "my-custom-plugin",
  "name": "My Custom Extractor",
  "version": "1.0.0",
  "description": "Extracts video media from custom sources.",
  "author": "Developer Name",
  "min_mangofetch_version": "0.8.2",
  "license": "GPL-3.0-or-later",
  "capabilities": ["custom_extractors", "custom_ui"],
  "nav": [
    {
      "route": "/my-plugin-settings",
      "label": {
        "en": "Custom Extractor Settings",
        "es": "Configuración del Extractor"
      },
      "group": "secondary",
      "order": 10
    }
  ]
}
```

---

## 🛠️ Compilation and Deployment

1. Set your crate type to `cdylib` in `Cargo.toml`:
   ```toml
   [lib]
   crate-type = ["cdylib"]
   ```
2. Build in release mode:
   ```bash
   cargo build --release
   ```
3. Copy the compiled library (`.so` on Linux, `.dylib` on macOS, `.dll` on Windows) and `manifest.json` into `<app_data_dir>/plugins/`:
   - **Linux**: `~/.local/share/mangofetch/plugins/`
   - **macOS**: `~/Library/Application Support/mangofetch/plugins/`
   - **Windows**: `%APPDATA%\mangofetch\plugins\`
   - Or `<MANGOFETCH_DATA_DIR>/plugins/` when overridden.
