# AutoWSGR 原生（Rust）后端

实现主包（纯 Python）中不便完成、或对性能有较高要求的功能。目前已提供**游戏截图的图像识别**；
后续计划增加通过 scrcpy/adb 进行的设备控制等。

基于 [huan-yp](https://github.com/huan-yp) 的代码重写。

## 图像接口

`autowsgr_native.recognition` 接收 NumPy 数组，公开三个接口。

| 接口 | 输入 | 输出 |
| --- | --- | --- |
| `locate` | BGR 截图 | 舰名行带的上下边界 |
| `GlyphMatcher` | 灰度模板、可选的区域矩阵和待匹配图块 | 各图块命中的模板序号，未命中时为 `None` |
| `recognize_map` | BGR 地图裁图 | 节点字母，无有效连通块时返回 NUL（`\x00`） |

三个接口均按 NumPy 的逻辑索引读取 `uint8` 像素。行优先连续数组可直接借用，
列优先数组、转置视图和带步长的裁图会在绑定层按行展开，调用方无须提前复制。

### 从 0.3 升级

0.4 移除了 `autowsgr_native.vessel_type` 和 `recognize_enemy`。舰种、百科校验、
游戏模板和业务代号由 [AutoWSGR](https://github.com/OpenWSGR/AutoWSGR/blob/main/docs/developer/vessel-types.md)
维护。依赖业务结果的调用方使用主仓的 `ApiDll.recognize_enemy`。
旧记录里的 `BG` 表示大巡，新版主仓使用 `CBG` 表示大巡，`BG` 表示防战。

只需要匹配像素的调用方可以复用一个匹配器。模板与输入均为形状 `(16, 32)` 的
`uint8` 灰度数组。构造时一次性预处理非空模板集合，模板不能是纯色。下面的例子
不需要下载样本或安装 OpenCV。

```python
import numpy as np
from autowsgr_native.recognition import GlyphMatcher

a, b = np.random.default_rng(312).integers(0, 255, (2, 16, 32), dtype=np.uint8)
matcher = GlyphMatcher([a, b])
assert matcher.match_indices([b, np.zeros_like(a), a]) == [1, None, 0]
```

默认比较整图。传入 N×N 的 `regions` 矩阵可按候选组合切换比较区域。
`regions[i][j]` 是当前最佳模板为 j 时，候选模板 i 的比较区域，可选 `full`、
`left`、`right`。首个候选比较整图，距离相同时保留较早的序号。输出下标从 0 开始，
仅在这组模板及其当前顺序下有效。

## 结构

- `src/recognition/` 实现定位、字符图块匹配和地图识别，不依赖 Python 或游戏模板。
- `python_bindings/` 通过 PyO3 暴露数组接口，负责输入校验和非连续数组转换。
- `python/autowsgr_native/` 提供公开的导入路径和 Python 类型声明。

## 本地开发

准备 [rustup](https://rustup.rs/) 和 [uv](https://docs.astral.sh/uv/)，在仓库根目录执行以下命令。
开发工具链由 `rust-toolchain.toml` 固定。Python 由 uv 按 `.python-version` 安装和管理。

```sh
rustup toolchain install
uv venv --managed-python
uv sync --managed-python --locked
uv run --no-sync pre-commit install
```

修改 Rust 代码后，用 `uv run --no-sync maturin develop --release --locked` 重新编译本地扩展。
仅测试 Rust 核心时可直接运行 `cargo test --locked -p autowsgr_native`。
以下命令检查整个工作区及安装后的 Python 包。

```sh
uv run --no-sync pre-commit run --all-files
uv run --no-sync cargo clippy --workspace --all-targets --locked -- -D warnings
uv run --no-sync cargo test --workspace --locked
uv run --no-sync cargo doc --workspace --no-deps --locked
uv run --no-sync maturin build --release --locked --out dist
uv run --managed-python --no-project --isolated --with dist/*.whl python tests/wheel_smoke.py
```

最后一条命令使用 Bash 通配符，确保 `dist` 中只有本次构建的 wheel。
在 PowerShell 中可将 `dist/*.whl` 换成实际文件路径。

在 Linux 上，如果 PyO3 测试程序找不到 `libpython`，可以只在运行工作区测试时加入
当前 uv 环境的库目录。

```sh
libdir=$(uv run --no-sync python -c 'import sysconfig; print(sysconfig.get_config_var("LIBDIR"))')
LD_LIBRARY_PATH="$libdir${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" uv run --no-sync cargo test --workspace --locked
```

CI 在四个平台用 NumPy 独立验证安装后的 wheel，并把 Linux wheel 安装到固定提交的
AutoWSGR 环境中回放游戏样本。联测只在临时检出的主仓中将 Native 依赖改为候选
wheel 的确切版本，其他依赖沿用主仓锁文件。更新 CI 中的主仓提交时，复核测试路径，
覆盖舰队、规则和节点。发版前还应在主仓全量测试候选 wheel。

## 发行范围

运行时只依赖 NumPy。调用者可以自行选择图像解码库，本包不安装任何 OpenCV 发行包。

从 0.4 开发线起，预编译 wheel 面向 Windows x64、macOS ARM64、Linux glibc x86_64 和
ARM64。每个目标发布一个 `cp312-abi3` wheel，支持普通 CPython 3.12 起的兼容版本。
不再单独构建自由线程解释器、32 位、musl 等目标。源码包仍提供，自行编译需要相应
平台依赖、Rust 1.88.0 或更高版本，以及 `maturin>=1.9.4,<2.0`。
安装预编译 wheel 无需 Rust 或 maturin。0.3 维护线沿用原平台范围。

## 发布流程

核对 Cargo 工作区版本和锁文件后，在已验证的提交上打标签。标签必须与 Python
发行包的版本号完全一致，不带 `v` 前缀。合并 PR 本身不会发版。

1. 推送标签后，[CI](.github/workflows/CI.yml) 运行质量检查和联测，校验 4 个 wheel
   和 1 个源码包的文件名，并将这些文件发布到 [PyPI](https://pypi.org/project/autowsgr-native/)。
2. PyPI 发布成功后，`GitHub Release` 任务为同一标签创建[发布页](https://github.com/OpenWSGR/AutoWSGR-Native/releases)，
   链接该版本的 PyPI 文件，并从当前分支上一个正式版本开始自动生成更新说明。
   测试版会标为预发布。

如果只有 `GitHub Release` 失败，在原运行中重跑失败的任务即可。已发布的说明会保留。
如有同名草稿，任务会停止，需由维护者检查草稿后再发布。
