# Tempo UI `v0.5.0`

**English** | [简体中文](README.zh-CN.md)

**Tempo UI** is a modern, cross-platform component library for Rust + Slint applications. It focuses on restrained geometry, crisp `1px` borders, layered light/dark surfaces, and cohesive decelerated motion across both desktop and mobile viewports.

![Tempo UI Desktop & Mobile Overview](docs/images/catalog-desktop.png)

## Highlights

- **Restrained Geometry & Soft Layered Surfaces**: Compact `4px / 6px / 8px / 10px` radii and crisp hairline borders. Both light and dark themes avoid harsh pure white (`#FFFFFF`) and pure black (`#000000`), separating canvas, navigation rail, cards, and elevated overlays cleanly.
- **Unified Desktop & Mobile Adaptation**: `TempoNavigationShell` seamlessly adapts between an expanded desktop sidebar, a compact navigation rail (with bottom-pinned unified `footer-destinations`), and a mobile bottom bar. `TempoToastHost` renders as a top-right notification card on desktop and a compact bottom bar on mobile; pickers and `TempoTransfer` automatically adapt to narrow viewports.
- **Cohesive Motion System**: Standardized decelerated easing across transitions, drawers, dialogs, dropdowns, and sliding controls, with `TempoRouteTransition` (`none` / `fade-through` / `shared-axis-x` / `shared-axis-y`) and global `TempoMotionSettings.reduced` support.
- **Cross-Platform CJK Font Fallbacks**: Built-in `tempo_ui::fonts::configure_cjk_fallbacks()` configures locale-aware Simplified/Traditional Chinese, Japanese, and Korean fallback chains plus `GenericFamily::SansSerif` for Slint/fontique across Linux, Windows, macOS, and Android.

### Dark Theme & Mobile Layouts

![Tempo UI Dark Desktop](docs/images/catalog-desktop-dark.png)

![Tempo UI Mobile Light, Dark, and Lists](docs/images/catalog-compact.png)

## Component Inventory (58+)

| Category | Components |
| :--- | :--- |
| **Actions & Buttons** | `TempoButton` (7 semantic variants), `TempoIconButton`, `TempoSplitButton`, `TempoFloatingActionButton`, `TempoLink`, `TempoMenuButton` |
| **Inputs & Selection** | `TempoTextField` (clear button & password reveal), `TempoTextArea`, `TempoSearch`, `TempoComboBox`, `TempoDatePicker`, `TempoTimePicker`, `TempoCheckBox`, `TempoRadioButton`, `TempoSwitch`, `TempoSpinBox`, `TempoSlider`, `TempoRangeSlider`, `TempoRate`, `TempoChip`, `TempoColorPicker`, `TempoSelectionTile`, `TempoRadioTile`, `TempoSwitchTile`, `TempoSegmentedControl` |
| **Navigation & Layout** | `TempoNavigationShell`, `TempoNav`, `TempoAppBar`, `TempoPageHead`, `TempoPage`, `TempoAdaptiveSplit`, `TempoSplitPane`, `TempoTabBar`, `TempoButtonGroupTabBar`, `TempoBreadcrumb`, `TempoPagination`, `TempoStepBar`, `TempoIndexedStack`, `TempoVirtualList`, `TempoReorderList`, `TempoRefresh` |
| **Feedback & Overlays** | `TempoDialog`, `TempoSheet`, `TempoDrawer`, `TempoPopover`, `TempoImageViewer`, `TempoToastHost`, `TempoInfoBar`, `TempoBanner`, `TempoProgressBar`, `TempoProgressRing`, `TempoLoadingOverlay`, `TempoEmptyState`, `TempoSkeleton` |
| **Data & Display** | `TempoSurface`, `TempoClickableSurface`, `TempoCard`, `TempoSection`, `TempoTile`, `TempoExpander`, `TempoTable`, `TempoTreeView`, `TempoCalendar`, `TempoCarousel`, `TempoTransfer`, `TempoTimeline`, `TempoStatCard`, `TempoKeyValue`, `TempoAvatar`, `TempoBadge`, `TempoTag`, `TempoStatusDot`, `TempoKeyCap`, `TempoDivider` |

## Run the Showcase

Requires Rust 1.95+ and a graphical session:

```sh
cargo run --release --locked -p tempo-ui-showcase
```

Preview presets:

```sh
cargo run -p tempo-ui-showcase -- --dark           # Dark desktop
cargo run -p tempo-ui-showcase -- --wide           # Wide expanded sidebar & three-pane split
cargo run -p tempo-ui-showcase -- --compact        # Compact mobile light
cargo run -p tempo-ui-showcase -- --compact --dark # Compact mobile dark
```

Both FemtoVG and software rendering are supported (`SLINT_BACKEND=winit-software`).

## Quick Start

Register the `@tempo-ui` library path in your application's `build.rs` (tested with Slint `1.19.1`):

```rust
use std::{collections::HashMap, env, path::PathBuf};

fn main() {
    let project = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let libraries = HashMap::from([(
        "tempo-ui".into(),
        project.join("vendor/TempoUI/ui/index.slint"),
    )]);
    let config = slint_build::CompilerConfiguration::new().with_library_paths(libraries);
    slint_build::compile_with_config("ui/main.slint", config).unwrap();
}
```

Enable CJK font fallbacks before constructing your Slint window (with the `cjk-font-fallback` feature):

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tempo_ui::fonts::configure_cjk_fallbacks()?;
    // Create and run your Slint window...
    Ok(())
}
```

Import components directly in `.slint`:

```slint
import { TempoButton, TempoCard, TempoTheme } from "@tempo-ui";

export component App inherits Window {
    background: TempoTheme.background;

    VerticalLayout {
        padding: 16px;
        TempoCard {
            title: "Hello Tempo UI";
            TempoButton { label: "Continue"; }
        }
    }
}
```

### Mobile safe area

Use `TempoWindow` to read the live system insets and pass them to the top-level layout.

```slint
import { TempoWindow, TempoSafeArea } from "@tempo-ui";

export component App inherits TempoWindow {
    TempoSafeArea {
        insets: root.content-insets;
        Text { text: "Hello Tempo UI"; }
    }
}
```

Use either this wrapper for standalone content or `insets: root.content-insets;` on a top-level `TempoNavigationShell`. Do not inset both. For explicitly sized children, use the wrapper’s `content-width` and `content-height`. The window background stays full-bleed and the insets are normally zero on desktop.

### Mobile navigation and rendering

Wrap the window content in `TempoBackHandler`, forward the window’s focus to it, and handle `go-back` with your route stack. Return `false` at the root to allow the platform’s default action. Keep modal focus in the popup so it closes first.

Mobile defaults to `TempoMotionSettings.lightweight`: sheets, dialogs, toasts and route changes retain short transitions without animating full-window opacity. Android typography uses the system font scale via `TempoTokens.text-scale(1rem)`; desktop font sizes are unchanged.

## Verification

```sh
cargo test --workspace --locked
./scripts/check.sh
```

## Acknowledgements

- Special thanks to **[HandyControl](https://github.com/HandyOrg/HandyControl)** for inspiring many of our desktop control patterns, semantic color hierarchies, restrained corner proportions, and notification ergonomics.
- Thanks to **Microsoft Fluent Design** and **Fluent System Icons** for interaction inspiration and the icon set.
- Thanks to **Material Design 3** for motion principles and the **Slint** team for the cross-platform UI toolkit.

## License

Tempo UI is licensed under the [MIT License](LICENSE). Third-party notices are available in [LICENSES](LICENSES/).
