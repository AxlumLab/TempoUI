# Tempo UI `v0.5.1`

[English](README.md) | **简体中文**

**Tempo UI** 是一套面向 Rust + Slint 跨平台应用的现代组件库，专注于克制的几何比例、清晰的多层表面对比与一致的交互动效，覆盖桌面宽屏与移动窄屏的完整使用场景。

![Tempo UI 桌面与移动端总览](docs/images/catalog-desktop.png)

## 设计特色

- **克制圆角与柔和配色**：采用 `4px / 6px / 8px / 10px` 克制圆角与清晰 `1px` 描边；亮/暗两套主题均避免刺眼的纯白（`#FFFFFF`）与纯黑（`#000000`），通过画布、侧边栏、卡片与浮层四级表面色自然拉开空间层次。
- **桌面与移动一体化适配**：`TempoNavigationShell` 自动在桌面展开侧边栏、窄 Rail（含贴底统一页面切换的 `footer-destinations`）与移动端底部导航栏之间切换；`TempoToastHost` 在桌面端以右上角通知卡片展示，在移动端以底部居中紧凑条展示；`TempoTransfer`、`TempoDatePicker`、`TempoTimePicker` 均内置窄屏布局与视口边界防溢出。
- **统一动效体系**：全库统一使用快速响应、平滑落位的减速缓动曲线，提供 `TempoRouteTransition`（`none` / `fade-through` / `shared-axis-x` / `shared-axis-y`）及全局 `TempoMotionSettings.reduced` 减弱动态开关。
- **跟随系统字体与 CJK 回退**：支持 Android 和 Linux 桌面选择的系统界面字体，遇到缺字时保留简繁中文、日文和韩文回退。

### 暗色桌面与移动端布局

![Tempo UI 暗色桌面](docs/images/catalog-desktop-dark.png)

![Tempo UI 移动端亮色、暗色与列表](docs/images/catalog-compact.png)

## 组件一览（58+）

| 分类 | 组件 |
| :--- | :--- |
| **按钮与操作** | `TempoButton`（7 种语义变体）、`TempoIconButton`、`TempoSplitButton`、`TempoFloatingActionButton`、`TempoLink`、`TempoMenuButton` |
| **表单与选择** | `TempoTextField`（内置清除与密码显隐）、`TempoTextArea`、`TempoSearch`、`TempoComboBox`、`TempoDatePicker`、`TempoTimePicker`、`TempoCheckBox`、`TempoRadioButton`、`TempoSwitch`、`TempoSpinBox`、`TempoSlider`、`TempoRangeSlider`、`TempoRate`、`TempoChip`、`TempoColorPicker`、`TempoSelectionTile`、`TempoRadioTile`、`TempoSwitchTile`、`TempoSegmentedControl` |
| **导航与布局** | `TempoNavigationShell`、`TempoNav`、`TempoAppBar`、`TempoPageHead`、`TempoPage`、`TempoAdaptiveSplit`、`TempoSplitPane`、`TempoTabBar`、`TempoButtonGroupTabBar`、`TempoBreadcrumb`、`TempoPagination`、`TempoStepBar`、`TempoIndexedStack`、`TempoVirtualList`、`TempoReorderList`、`TempoRefresh` |
| **反馈与浮层** | `TempoDialog`、`TempoSheet`、`TempoDrawer`、`TempoPopover`、`TempoImageViewer`、`TempoToastHost`、`TempoInfoBar`、`TempoBanner`、`TempoProgressBar`、`TempoProgressRing`、`TempoLoadingOverlay`、`TempoEmptyState`、`TempoSkeleton` |
| **数据与展示** | `TempoSurface`、`TempoClickableSurface`、`TempoCard`、`TempoSection`、`TempoTile`、`TempoExpander`、`TempoTable`、`TempoTreeView`、`TempoCalendar`、`TempoCarousel`、`TempoTransfer`、`TempoTimeline`、`TempoStatCard`、`TempoKeyValue`、`TempoAvatar`、`TempoBadge`、`TempoTag`、`TempoStatusDot`、`TempoKeyCap`、`TempoDivider` |

## 运行 Showcase

需要 Rust 1.95+ 及图形环境：

```sh
cargo run --release --locked -p tempo-ui-showcase
```

常用预览参数：

```sh
cargo run -p tempo-ui-showcase -- --dark           # 暗色桌面
cargo run -p tempo-ui-showcase -- --wide           # 宽屏展开侧边栏与三栏布局
cargo run -p tempo-ui-showcase -- --compact        # 移动端窄屏布局
cargo run -p tempo-ui-showcase -- --compact --dark # 移动端暗色
```

支持 FemtoVG 与软件渲染器，可通过 `SLINT_BACKEND=winit-software` 切换软件渲染。

## 快速接入

Tempo UI 需要 Rust 1.95 或更新版本。将它添加为构建依赖，Slint 编译器就能找到组件文件。

```toml
[build-dependencies]
tempo-ui = "0.5.1"
slint-build = "=1.19.1"
```

在应用的 `build.rs` 注册 `@tempo-ui`。

```rust
use std::collections::HashMap;

fn main() {
    let libraries = HashMap::from([("tempo-ui".into(), tempo_ui::slint_library_path())]);
    let config = slint_build::CompilerConfiguration::new().with_library_paths(libraries);
    slint_build::compile_with_config("ui/main.slint", config).unwrap();
}
```

如需系统字体适配和 CJK 回退，也在 `[dependencies]` 下添加 `tempo-ui = { version = "0.5.1", features = ["cjk-font-fallback"] }`。在 UI 线程初始化 Slint 之前配置字体。

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tempo_ui::fonts::configure_system_fonts()?;
    // 创建并运行 Slint 窗口...
    Ok(())
}
```

Android 应在 `android_main` 中、`slint::android::init(app)` 之前调用。手动设置后端时，请在 `slint::platform::set_platform(...)` 之前调用。TempoUI 会使用 Android 10 及以上的系统匹配器，也会识别 ROM 公开的、可读取的自定义字体重定向。读不到设置时会回退到可发现的系统字体。Linux 会读取 KDE 或支持的 GNOME 系桌面配置，读不到时回退到 Fontconfig。

字体在启动时读取。需要手动指定时，可以在启动前将 `TEMPO_UI_FONT_FAMILY` 设为已安装的字体族，或将 `SLINT_DEFAULT_FONT` 设为可读取的字体文件路径。窗口显式设置的 `default-font-family` 或控件的 `font-family` 仍然优先。已有的 `configure_cjk_fallbacks()` 调用也会自动使用这套逻辑。

在 `.slint` 中直接导入组件：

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

### 移动端安全区

用 `TempoWindow` 读取实时系统安全区，并传给最外层布局。

```slint
import { TempoWindow, TempoSafeArea } from "@tempo-ui";

export component App inherits TempoWindow {
    TempoSafeArea {
        insets: root.content-insets;
        Text { text: "Hello Tempo UI"; }
    }
}
```

独立页面用这一层包装；如果最外层是 `TempoNavigationShell`，直接设置 `insets: root.content-insets;`，不要重复套用。子组件如需显式设置尺寸，请绑定安全区容器的 `content-width` 和 `content-height`。背景仍可铺到边缘，桌面端安全区通常为零。

### 移动端返回与渲染

用 `TempoBackHandler` 包住窗口内容，把窗口焦点转给它，在 `go-back` 中处理路由退栈。到根页时返回 `false`，交给系统默认处理。弹窗保留自己的焦点，可优先关闭。

移动端默认使用 `TempoMotionSettings.lightweight`，底部面板、弹窗、提示条和页面切换仍有短过渡，但不对整窗做透明度动画。Android 字体通过 `TempoTokens.text-scale(1rem)` 跟随系统字号，桌面字号保持不变。

## 验证与测试

```sh
cargo test --workspace --locked
./scripts/check.sh
```

## 致谢

- 衷心感谢 **[HandyControl](https://github.com/HandyOrg/HandyControl)**（WPF 开源控件库）：Tempo UI `v0.5.0` 的视觉语言、克制圆角比例、亮暗色彩分层、通知交互、语义色体系及大量桌面组件设计均深受 HandyControl 启发。
- 感谢 **Microsoft Fluent Design** 与 **Fluent System Icons** 提供的交互规范与图标资源。
- 感谢 **Material Design 3** 的动效规范与 **Slint** 团队打造的跨平台 UI 引擎。

## 许可证

本项目基于 [MIT License](LICENSE) 开源。第三方声明见 [LICENSES](LICENSES/)。
