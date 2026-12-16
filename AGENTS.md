# AutoWSGR-Native 开发约定

在仓库根目录运行命令。按 [README](README.md#本地开发) 用 rustup 和 uv 准备环境。
Rust 代码在 `src/`，PyO3 边界在 `python_bindings/`，公开接口和类型声明在
`python/autowsgr_native/`。游戏数据与业务规则由 AutoWSGR 主仓维护。

## 工具链和依赖

- `rust-toolchain.toml` 固定开发工具链。两个包继承根 `Cargo.toml` 中的最低 Rust
  版本和 lint 规则。调整版本时复查最低版本测试、Clippy 和 rustdoc。
- 用 `uv venv --managed-python` 创建虚拟环境，用 `uv sync --managed-python --locked`
  同步依赖。调整 Python 下限时一并检查 `.python-version`、PyO3 的 abi3 特性、
  Ruff、ty 和 CI 对 wheel 文件名的校验。
- 更新依赖时检查对应的 `Cargo.lock` 和 `uv.lock`，与清单修改一起提交。
  Python 扩展使用 maturin 构建。保持运行时依赖精简。
- Renovate 默认人工合并，仅为常规 `minor`、`patch`、`pin`、`digest` 更新和定期锁文件
  维护开启自动 squash 合入。主版本升级、Rust 工具链及 Rust 侧 `pyo3`、`numpy` 的
  次版本和主版本升级需单独审核。
  修改 CI 任务名或构建矩阵时，同步核对 `protect main` 规则集的必过检查名称。

## 提交前验证

使用约定式提交标题。先跑针对性测试，再执行以下检查。

```sh
uv run --no-sync pre-commit run --all-files
uv run --no-sync cargo clippy --workspace --all-targets --locked -- -D warnings
uv run --no-sync cargo test --workspace --locked
uv run --no-sync cargo doc --workspace --no-deps --locked
```

修改数组输入、绑定或打包时，按 README 构建并独立安装 wheel，运行
`tests/wheel_smoke.py`。变更公开接口时同步类型声明、文档和主仓兼容性用例。
CI 的主仓测试固定到已验证的提交。更新该提交时一起核对测试路径和断言。
