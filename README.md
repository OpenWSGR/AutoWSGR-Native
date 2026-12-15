# AutoWSGR 原生（Rust）后端

实现主包（纯 Python）中不便完成、或对性能有较高要求的功能。目前已提供**游戏截图的图像识别**；
后续计划增加通过 scrcpy/adb 进行的设备控制等。

基于 [huan-yp](https://github.com/huan-yp) 的代码重写。

## 功能

对外以 Python 子包形式提供，均由同一原生扩展 `autowsgr_native._native` 承载：

- `autowsgr_native.recognition`
  - `locate`：在战果截图中定位舰名文字所在的行带。
  - `recognize_enemy`：根据预先切分的字符图块识别敌方舰种。
  - `recognize_map`：识别地图节点的字母（`A`–`J`）。没有有效连通块时返回 NUL（`\x00`）。
- `autowsgr_native.vessel_type`
  - `VesselType`：舰种枚举（变体名为中文简称，如 `VesselType.驱逐`），支持中文全称/简称与英文代号互转。

## 结构

- `src/`：核心 Rust 库（`autowsgr_native`），识别功能以子模块组织（`image` / `locator` / `recognize_enemy` / `recognize_map`）。不依赖 pyo3，可独立 `cargo test`。
- `vessel_type/`：独立的舰种枚举 crate（`vessel_type`），开启 `pyo3` feature 时作为 Python 类暴露。
- `python_bindings/`：共享的 pyo3 绑定，将核心库编译为单一原生扩展 `autowsgr_native._native`。
- `python/autowsgr_native/`：Python 包，根包不导出任何内容，各功能以子包形式对外提供。
- `build.rs` + `TemplateData/`：编译期把 `TemplateData/` 下的舰种字模 PNG 打包为 `templates.bin`，供 `recognize_enemy` 运行时加载。
- `vessel_type/src/catalog.rs`：经过审核的舰种表。构建只读取本地表和模板。

## 舰种契约与 Wiki 核对

`recognize_enemy`、`as_english()` 和 `from_english()` 使用固定的识别代号。
例如 `VesselType.BG == VesselType.大巡`，`BBG` 表示导战，`AP` 表示补给，
`NotDef` 表示调谐。0.3 已公开的英文属性都保留。防战可用中文属性和
`from_english("AABG")` 查询，目前没有对应的识别模板，不扩展旧版英文属性集合。
可供用户配置的舰种、旧别名和规则由 AutoWSGR 决定。

[Wiki 页面](https://www.zjsnrwiki.com/wiki/舰船类型)仅用作参考，缩写可与协议代号不同。
需要核对时，在仓库根目录下载 MediaWiki 的 parse JSON，显式运行只读比较工具：

```sh
curl -fsSLG https://www.zjsnrwiki.com/api.php --data-urlencode 'page=舰船类型' \
  -d 'action=parse&prop=wikitext&format=json&formatversion=2' -o /tmp/vessels.json
cargo run --locked -p vessel_type --example compare_wiki -- /tmp/vessels.json
```

也可使用已保存的同格式 JSON。比较工具报告新增、缺失、全称和参考缩写变化。
不再读取 `VESSEL_TYPE_INPUT` 或 `VESSEL_TYPE_OFFLINE`。若需采纳差异，手动审核
`catalog.rs` 和 Python 类型存根，保持已有代号的语义不变。识别新舰种还需提供
模板及回归样本，并验证主仓能正确解释结果。

## 构建

本项目使用 [maturin](https://www.maturin.rs/) 构建 Python 扩展：

```sh
# 安装到当前环境（开发模式）
maturin develop --release

# 或构建 wheel
maturin build --release
```

## 测试

核心库（不依赖 pyo3）可用 `cargo test` 直接运行：

```sh
cargo test --locked --all-targets -p autowsgr_native -p vessel_type
```

CI 还会把 Linux wheel 安装到固定版本的主仓测试环境。升级主仓基准时，
修改 CI 中的提交 SHA 并复核舰种、舰队规则和节点测试。发版前另用最新主仓全量复验。

## 发行范围

运行时只依赖 NumPy。调用者可以自行选择图像解码库，本包不安装任何 OpenCV 发行包。

从 0.4 开发线起，预编译 wheel 面向 Windows x64、macOS ARM64、Linux glibc x86_64 和
ARM64。每个目标发布一个 `cp312-abi3` wheel，支持普通 CPython 3.12 起的兼容版本。
不再单独构建自由线程解释器、32 位、musl 等目标。源码包仍提供，自行编译需要相应
Rust 工具链及平台依赖。0.3 维护线沿用原平台范围。

发版前需核对 Cargo 工作区版本，标签使用与 Python 发行包完全相同的版本号（不带 v）。
只有标签运行才允许上传 PyPI。CI 会验证 4 个 wheel 和 1 个源码包的文件名。
