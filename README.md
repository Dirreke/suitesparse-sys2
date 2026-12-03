# suitesparse-sys2

SuiteSparse 的 Rust FFI 绑定。代码 fork 自
[martinjrobins/suitesparse-sys](https://github.com/martinjrobins/suitesparse-sys)，
在此基础上继续开发、独立维护。保留原项目的提交历史、作者信息和 MIT 许可证声明。
原生源码来自 [SuiteSparse](https://github.com/DrTimothyAldenDavis/SuiteSparse)，
各组件仍遵循各自的许可证。

目前 crate 名仍为 `suitesparse_sys`，版本仍为 `0.1.4`；仓库名中的 `2` 不改变
Rust 导入方式。尚未向 crates.io 发布新包。

## 使用系统安装的库

默认启用 `klu,amd,colamd,btf`，动态链接已有原生库，不会自动下载和编译 SuiteSparse。
构建需要 Clang/libclang，以便根据实际头文件生成绑定。

```bash
export SUITESPARSE_LIBRARY_DIR=/usr/lib/x86_64-linux-gnu
export SUITESPARSE_INCLUDE_DIR=/usr/include/suitesparse
cargo test
```

可以通过 Git 提交号固定依赖，避免远程分支变化影响构建：

```toml
suitesparse_sys = { git = "https://github.com/Dirreke/suitesparse-sys2", rev = "具体提交号" }
```

`SUITESPARSE_LIBRARY_DIR` 和 `SUITESPARSE_INCLUDE_DIR` 变化时，Cargo 会重新运行
构建脚本。头文件与库必须来自同一目标架构和兼容版本。

## 从源码构建

```bash
git submodule update --init --recursive
cargo test --features build_vendor
cargo test --features build_vendor,static_libraries
```

`build_vendor` 使用 `vendor` 子模块固定的 SuiteSparse 7.14.1。构建需要 CMake 3.23 或更新版本、
C/C++ 编译器，以及所选组件的依赖。默认 KLU 组合不使用 BLAS；选择 CHOLMOD、
UMFPACK、SPQR 等组件时，需要另行准备对应依赖。

GNU 编译器仅对复数 KLU 源码关闭 SLP 向量化，其他源码保留默认优化。

## 交叉编译

推荐先为目标架构安装原生库，再设置两个 `SUITESPARSE_*_DIR` 变量。
例如 AArch64 GNU/Linux：

```bash
export SUITESPARSE_LIBRARY_DIR=/path/to/aarch64/lib
export SUITESPARSE_INCLUDE_DIR=/path/to/aarch64/include/suitesparse
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export BINDGEN_EXTRA_CLANG_ARGS="--sysroot=$(aarch64-linux-gnu-gcc --print-sysroot)"
cargo build --target aarch64-unknown-linux-gnu
```

运行交叉编译的测试还需要目标机器或 QEMU，以及匹配的运行库和 C 运行时。
`cargo check` 不会验证最终链接和加载，不能替代运行测试。

## 功能开关

| 开关 | 含义 |
| --- | --- |
| `build_vendor` | 编译仓库内固定版本的原生源码 |
| `static_libraries` | 静态链接所选组件 |
| `openmp` | 为支持的组件启用 OpenMP |
| `klu` | KLU 稀疏 LU 分解 |
| `amd`、`camd` | 近似最小度排序及其约束版本 |
| `colamd`、`ccolamd` | 列近似最小度排序及其约束版本 |
| `btf` | 块三角形分解排序 |
| `cholmod` | 稀疏 Cholesky 分解 |
| `cxsparse`、`ldl` | 其他稀疏运算和 LDL 分解 |
| `umfpack`、`paru`、`spqr` | 稀疏 LU、并行 LU 和 QR 分解 |
| `mongoose`、`rbio`、`spex` | 图划分、矩阵读写和精确稀疏计算 |
| `graphblas`、`lagraph` | GraphBLAS 与图算法 |

各组件的可用性和原生依赖以 SuiteSparse 对应版本为准；未列出的构建组合尚未验证。
