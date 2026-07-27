<h1 align="center">
  <img src="./src-tauri/icons/icon.png" alt="Clash" width="128" />
  <br>
  YIZ Edition of <a href="https://github.com/clash-verge-rev/clash-verge-rev/">Clash Verge Rev</a>
  <br>
</h1>

<h3 align="center">
A Clash Meta GUI based on <a href="https://github.com/tauri-apps/tauri">Tauri</a>.
</h3>

<p align="center">
  Languages:
  <a href="./README.md">简体中文</a> ·
  <a href="./docs/README_en.md">English</a> ·
  <a href="./docs/README_es.md">Español</a> ·
  <a href="./docs/README_ru.md">Русский</a> ·
  <a href="./docs/README_ja.md">日本語</a> ·
  <a href="./docs/README_ko.md">한국어</a> ·
  <a href="./docs/README_fa.md">فارسی</a>
</p>

## Preview

| Dark                             | Light                             |
| -------------------------------- | --------------------------------- |
| ![预览](./docs/preview_dark.png) | ![预览](./docs/preview_light.png) |

## YIZ Edition

### YIZ Features

- 默认开启选项：TUN 模式、系统代理模式、开机自启、外部控制器；
- 订阅：包含内置的YIZ默认订阅；
- 全局扩展：包含硬编码的全局扩展脚本和全局扩展覆写配置；
- 更新：使用YIZ内部的[更新代理服务](https://github.com/YIZTDs/YizUpdateServer)进行应用更新检查以及默认订阅更新；
- UI：切换新的应用图标；更新UI主题风格；隐藏非必要的选项至管理员模式(设置页面通过`Ctrl+Shift+Y`进入)；
- 注册表：注册表添加 YIZ 相关变量，方便识别 YIZ Gateway；
- 安装程序：自动卸载本机的 Clash Verge Rev，避免与 YIZ Gateway 发生冲突。

### YIZ Dev Tips

- YIZ Edition 启动时会强制写入全局 Merge/Script 与默认订阅参数。 要修改内置内容，请编辑以下文件：
  - `yiz/builtin/yiz_global_merge.yaml`
  - `yiz/builtin/yiz_global_script.js`
  - `yiz/builtin/yiz_default_profile.yaml`
- 使用 YIZ 版本特定的的签名密钥进行签名，参见: [yiz tauri 目录](./yiz/.tauri/)。
- 更新订阅和应用依赖于：[YizUpdateServer](https://github.com/YIZTDs/YizUpdateServer)
  - 编辑订阅链接：http://10.0.0.16:56080/admin
- YIZ Edition frontend gates use the compile-time flag `VITE_YIZ_EDITION`. `dev:yiz` / `build:yiz` and related scripts inject this flag automatically.

## Install

请到发布页面下载对应的安装包：[Release page](https://github.com/clash-verge-rev/clash-verge-rev/releases)<br>
Go to the [Release page](https://github.com/clash-verge-rev/clash-verge-rev/releases) to download the corresponding installation package<br>
Supports Windows (x64/x86), Linux (x64/arm64) and macOS 11+ (intel/apple).

#### 安装说明和常见问题，请到 [文档页](https://clash-verge-rev.github.io/) 查看

---

## Features

- 基于性能强劲的 Rust 和 Tauri 2 框架
- 内置[Clash.Meta(mihomo)](https://github.com/MetaCubeX/mihomo)内核，并支持切换 `Alpha` 版本内核。
- 简洁美观的用户界面，支持自定义主题颜色、代理组/托盘图标以及 `CSS Injection`。
- 配置文件管理和增强（Merge 和 Script），配置文件语法提示。
- 系统代理和守卫、`TUN(虚拟网卡)` 模式。
- 可视化节点和规则编辑
- WebDav 配置备份和同步

### FAQ

Refer to [Doc FAQ Page](https://clash-verge-rev.github.io/faq/windows.html)

## Development

See [CONTRIBUTING.md](./CONTRIBUTING.md) for more details.

To run the development server, execute the following commands after all prerequisites for **Tauri** are installed:

```shell
pnpm i
pnpm run prebuild
pnpm dev
```

### Release tag & remote build

YIZ Edition 使用两次独立构建完成发布：先发布 RC 供人工验收，再发布稳定版供内网客户端更新。标签必须指向已经推送到远端 `main` 的提交，否则 Release workflow 会拒绝构建。

以 `v2.4.7-rc.0` 和 `v2.4.7-yiz.0` 为例：

1. 同步 `main`，确认工作区干净，并检查远端不存在目标标签。
2. 在 `Changelog.md` 顶部添加 `## v2.4.7-yiz.0` 更新说明草稿。
3. 运行 `pnpm release-version 2.4.7-rc.0`。该命令必须同步更新：
   - `package.json`
   - `src-tauri/Cargo.toml`
   - `src-tauri/tauri.conf.json`
   - `src-tauri/tauri.yiz.conf.json`
4. 完成本地检查和 YIZ 构建，提交并推送 RC 版本到 `main`。
5. 创建并推送附注标签 `v2.4.7-rc.0`。RC 会作为 GitHub prerelease 构建，不会更新稳定版客户端。
6. 从 RC Release 下载并实际验收 Windows x64 普通版和内置 WebView2 版；同时检查 Windows ARM64 两种安装包及其 `.sig` 文件完整。
7. 根据验收结果定稿 `Changelog.md`，运行 `pnpm release-version 2.4.7-yiz.0`，提交并推送稳定版到 `main`。
8. 创建并推送附注标签 `v2.4.7-yiz.0`。稳定版工作流会发布 Release，并更新普通版和内置 WebView2 版的更新元数据。
9. 等待整个 Release workflow 成功后，分别验证内网更新服务的 `/stable/default` 和 `/stable/webview2` 通道，再用旧版客户端完成一次端到端更新。

不要使用 `pnpm publish-version` 执行正式发布；该命令会在版本修改尚未提交时创建标签，标签可能指向旧版本提交。

```shell
git fetch origin
git checkout main
git pull --ff-only

pnpm release-version 2.4.7-rc.0
# 编辑 Changelog.md，运行检查，提交并推送 main
git tag -a v2.4.7-rc.0 -m "v2.4.7-rc.0"
git push origin v2.4.7-rc.0

# RC 验收通过并定稿 Changelog.md 后
pnpm release-version 2.4.7-yiz.0
# 提交并推送 main
git tag -a v2.4.7-yiz.0 -m "v2.4.7-yiz.0"
git push origin v2.4.7-yiz.0
```

## Acknowledgement

Clash Verge rev was based on or inspired by these projects and so on:

- [zzzgydi/clash-verge](https://github.com/zzzgydi/clash-verge): A Clash GUI based on tauri. Supports Windows, macOS and Linux.
- [tauri-apps/tauri](https://github.com/tauri-apps/tauri): Build smaller, faster, and more secure desktop applications with a web frontend.
- [Dreamacro/clash](https://github.com/Dreamacro/clash): A rule-based tunnel in Go.
- [MetaCubeX/mihomo](https://github.com/MetaCubeX/mihomo): A rule-based tunnel in Go.
- [Fndroid/clash_for_windows_pkg](https://github.com/Fndroid/clash_for_windows_pkg): A Windows/macOS GUI based on Clash.
- [vitejs/vite](https://github.com/vitejs/vite): Next generation frontend tooling. It's fast!

## License

GPL-3.0 License. See [License here](./LICENSE) for details.
