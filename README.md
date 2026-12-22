<div align="center">
    <img src="docs/assets/featured-image.png" alt="Roblox Slang" height="300" />
</div>

<div>&nbsp;</div>

<div align="center">

[![Version](https://img.shields.io/github/v/release/rbx-collective/roblox-slang?style=for-the-badge&logo=github)](https://github.com/rbx-collective/roblox-slang/releases)
[![Roblox](https://img.shields.io/badge/Platform-Roblox-00A2FF?style=for-the-badge&logo=roblox&logoColor=white)](https://www.roblox.com)
[![Rust](https://img.shields.io/badge/Built_with-Rust-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Generates](https://img.shields.io/badge/Generates-Luau-00A2FF?style=for-the-badge&logo=lua&logoColor=white)](https://luau-lang.org)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)
[![Tests](https://img.shields.io/badge/Tests-405_passing-success?style=for-the-badge)](tests/)

</div>

<hr />

**Roblox Slang** generates type-safe Luau modules, LSP type definitions, and Roblox Cloud CSV files from JSON or YAML translation files.

## Why Roblox Slang

Roblox's `translator:FormatByKey("UI_Buttons_Confirm")` takes raw string keys. Typos fail at runtime and get no IDE autocomplete. Roblox Slang generates typed methods so typos fail type checking instead.

```lua
local t = Translations.new("en")
local text = t.ui.buttons:confirm() -- Typed with autocomplete
```

## What it does

- Generates typed Luau modules (`Translations.lua`) and LSP definitions (`types/Translations.d.luau`) with no runtime dependencies.
- Supports `embedded` (default), `cloud`, and `hybrid` runtime modes.
- Handles string interpolation (`{name}`, `{count:int}`, `{amount:fixed}`) and CLDR plural categories (`zero`, `one`, `two`, `few`, `many`, `other`).
- Supports nested namespaces such as `t.ui.buttons.primary:buy()`, sanitizing hyphens and Luau keywords.
- Reads JSON or YAML inputs, watches files for changes (`--watch`), and merges per-locale overrides from `overrides.yaml`.
- Exports and imports Roblox Cloud CSV files and syncs with Roblox Cloud Localization Tables.

## Installation

### Rokit

Install [Rokit](https://github.com/rojo-rbx/rokit), then add Roblox Slang to your project or globally:

```bash
rokit add rbx-collective/roblox-slang
rokit add --global rbx-collective/roblox-slang
```

Or pin it in `rokit.toml`:

```toml
[tools]
roblox-slang = "rbx-collective/roblox-slang@<latest-version>"
```

### Pre-built binaries

Download a pre-built archive for Linux, Windows, or macOS from [Releases](https://github.com/rbx-collective/roblox-slang/releases), extract it, and add the binary to your `PATH`.

### Cargo

```bash
cargo install roblox-slang

# Or build from this repository
git clone https://github.com/rbx-collective/roblox-slang.git
cd roblox-slang
cargo install --locked --path .
```

### Verify

```bash
roblox-slang --version
# roblox-slang <latest-version>
# roblox-slang under rbx-collective
# Copyright (c) 2026 Iqbal F & RBXCollective
```

## Quick start

### 1. Initialize a project

```bash
roblox-slang init
```

This creates `slang-roblox.yaml` and `translations/en.json`.

### 2. Add translation files

`translations/en.json`:

```json
{
  "ui": {
    "buttons": {
      "buy": "Buy",
      "sell": "Sell"
    },
    "messages": {
      "greeting": "Hello, {name}!",
      "items": {
        "zero": "No items",
        "one": "1 item",
        "other": "{count} items"
      }
    }
  }
}
```

`translations/id.json`:

```json
{
  "ui": {
    "buttons": {
      "buy": "Beli",
      "sell": "Jual"
    },
    "messages": {
      "greeting": "Halo, {name}!",
      "items": {
        "zero": "Tidak ada item",
        "one": "1 item",
        "other": "{count} item"
      }
    }
  }
}
```

### 3. Build

```bash
roblox-slang build
roblox-slang build --watch
```

This writes three files to `output_directory`:

- `Translations.lua` for the runtime module.
- `types/Translations.d.luau` for LSP type definitions.
- `roblox_upload.csv` for Roblox Cloud upload.

### 4. Add the output to your game

- **Roblox Studio.** Copy `output/Translations.lua` into `ReplicatedStorage` as a `ModuleScript` named `Translations`. Copy `output/types/Translations.d.luau` if your editor uses `.d.luau` definitions.
- **Rojo.** Point `output_directory` in `slang-roblox.yaml` at your Rojo-tracked path (for example `src/ReplicatedStorage/Translations`), run `roblox-slang build`, and let Rojo sync the files.

```json
{
  "name": "MyGame",
  "tree": {
    "$className": "DataModel",
    "ReplicatedStorage": {
      "$className": "ReplicatedStorage",
      "$path": "src/ReplicatedStorage"
    }
  }
}
```

### 5. Call from Luau

```lua
local Translations = require(ReplicatedStorage.Translations)

local t = Translations.new("en")
print(t.ui.buttons:buy()) -- "Buy"
print(t.ui.messages:greeting({ name = "Player123" })) -- "Hello, Player123!"
print(t.ui.messages:items(0)) -- "No items"
print(t.ui.messages:items(1)) -- "1 item"
print(t.ui.messages:items(5)) -- "5 items"

t:setLocale("id")
print(t.ui.buttons:buy()) -- "Beli"

-- Auto-detect player locale (works in embedded, cloud, and hybrid modes)
local playerTranslations = Translations.newForPlayer(player)
```

Use colon calls on namespace methods (for example `t.ui.buttons.primary:buy()`).

## Configuration

`slang-roblox.yaml`:

```yaml
base_locale: en
supported_locales:
  - en
  - id
input_directory: translations
output_directory: output

# Validated in config; not currently applied during code generation
namespace: null

localization:
  mode: embedded # embedded | cloud | hybrid

overrides:
  enabled: true
  file: overrides.yaml

analytics:
  enabled: true
  track_missing: true
  track_usage: true
```

## Localization modes

| Mode | Behavior | Requirements |
| --- | --- | --- |
| `embedded` (default) | Reads translations from the generated table. Works offline with direct table lookups. | None |
| `cloud` | Reads translations from `LocalizationService` only. Works with Automatic Text Capture and Translator Portal. | `roblox-slang upload` and `cloud` config |
| `hybrid` | Queries `LocalizationService` first and falls back to the embedded table on failure. | `cloud` config for cloud lookups |

`Translations.newForPlayer(player)` works in all three modes. It reads and normalizes `player.LocaleId`, falling back to `base_locale`.

## Overrides

`overrides.yaml` replaces specific keys per locale without editing source translation files (useful for A/B tests or seasonal text). Overrides take precedence over `translations/*.json` and `translations/*.yaml`.

```yaml
en:
  ui.buttons.buy: "Purchase Now!"
id:
  ui.buttons.buy: "Beli Sekarang!"
```

## Commands

| Command | Purpose |
| --- | --- |
| `roblox-slang init` | Create `slang-roblox.yaml` and `translations/en.json` |
| `roblox-slang init --with-overrides` | Create the project files plus `overrides.yaml` |
| `roblox-slang build` | Generate Luau, `.d.luau`, and CSV outputs once |
| `roblox-slang build --watch` | Rebuild when translation or enabled override files change |
| `roblox-slang upload` | Upload local translations to Roblox Cloud |
| `roblox-slang download` | Download Roblox Cloud translations into local files |
| `roblox-slang sync` | Sync local and cloud translations with a merge strategy |
| `roblox-slang import <CSV_FILE>` | Convert a Roblox CSV file into JSON translation files |
| `roblox-slang validate --all` | Run missing, unused, conflict, and coverage checks |
| `roblox-slang migrate --from <format>` | Convert `custom-json` or `gettext` files into JSON |

See [CLI reference](docs/reference/cli-reference.md) for all flags.

## Roblox Cloud sync

1. Create an API key on [Creator Dashboard](https://create.roblox.com/dashboard/credentials).
2. Export it in your shell:

```bash
export ROBLOX_CLOUD_API_KEY=your_api_key_here
```

3. Add table metadata in `slang-roblox.yaml` (omit `api_key` from the file so secrets stay out of git):

```yaml
cloud:
  table_id: YOUR_TABLE_ID
  game_id: YOUR_GAME_ID
  strategy: merge # overwrite | merge | skip-conflicts
```

4. Run sync commands:

```bash
roblox-slang upload --table-id YOUR_TABLE_ID
roblox-slang download --table-id YOUR_TABLE_ID
roblox-slang sync --table-id YOUR_TABLE_ID --strategy merge
```

Merge strategies:

- **`overwrite`.** Upload all local translations and overwrite cloud values.
- **`merge`.** Upload local-only keys, download cloud-only keys, and prefer cloud values on conflicts.
- **`skip-conflicts`.** Upload local-only keys, download cloud-only keys, and write conflicts to `output/conflicts.yaml`.

See [Roblox Cloud guide](docs/guides/roblox-cloud.md) for setup details.

## Documentation

- [Documentation index](docs/index.md)
- [Getting started](docs/getting-started.md)
- [Configuration](docs/guides/configuration.md)
- [String interpolation](docs/guides/string-interpolation.md)
- [Pluralization](docs/guides/pluralization.md)
- [Roblox Cloud guide](docs/guides/roblox-cloud.md)
- [Rojo integration](docs/integration/rojo.md)
- [CLI reference](docs/reference/cli-reference.md)

## Examples

See [tests/basic/](tests/basic/) for a multi-locale example project.

## Development

Requires Rust `1.88` or newer.

```bash
git clone https://github.com/rbx-collective/roblox-slang.git
cd roblox-slang
cargo build
cargo test
cargo run -- --help
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT License. See [LICENSE](LICENSE).

## References

- [Roblox localization docs](https://create.roblox.com/docs/production/localization)
- [Unicode CLDR plural rules](https://cldr.unicode.org/)
- [Luau language reference](https://luau-lang.org/)
