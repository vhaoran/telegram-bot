# Rust Edition 2018 → 2024 升级可行性分析

> 对象：`telegram-bot` workspace（`lib` + `raw`，两处 `edition = "2018"`）
> 方法：在 `/tmp` 的仓库副本上真实执行两级迁移（2018→2021→2024），跑编译、测试与 clippy；**原仓库未改动**
> 环境：rustc 1.99.0（2026-09-28），cargo 1.99.0

---

## 一、结论

1. **可行，风险低。** 实测 2018→2024 全程由 `cargo fix --edition` 自动完成代码改造，共 **5 个文件、34 行**；改完编译 0 error，`raw` 单测 4/4、`lib` 单测 3/4（失败的 1 个是原本就需要本地代理的用例）、doctest 6/6。
2. **手工只需要 3 步**：两个 `Cargo.toml` 改 `edition = "2024"`、workspace 根加 `resolver = "3"`、补 `rust-version` 声明。
3. **前置条件**：rustc ≥ 1.85（本机 1.99 满足）；**但必须先修 3 个既有问题**，否则 `cargo fix` 会因为工作区编译失败直接中断（实测）。
4. **对下游零破坏**：edition 是 per-crate 的，调用方继续用 2018 编译没有任何问题。唯一代价是 **MSRV 抬到 1.85**。
5. **收益是"跟生态对齐"，不是功能**：本仓库代码风格已经不需要 2018 才能写；升级主要解决未来新依赖默认 2024/2021 时的麻烦，以及更严格的模式匹配/捕获语义。

---

## 二、前置条件核对

| 条件 | 现状 | 结论 |
| --- | --- | --- |
| rustc 版本 | 1.99.0 stable | ✅ 远超 edition 2024 的 1.85 门槛 |
| `rust-toolchain` | 内容只有 `stable`（未锁版本） | ⚠️ 建议改为固定版本，否则 CI 漂移 |
| 依赖 | `reqwest 0.11`、`hyper 0.14`、`bson 2.13` 等 | ✅ 都是老 edition，各自独立编译，不受影响 |
| edition 作用域 | `lib/Cargo.toml:5`、`raw/Cargo.toml:5` | ✅ 只影响本 crate |
| workspace resolver | 虚拟清单未声明 → 默认 `resolver = "1"` | ⚠️ 迁到 2024 会报 warning，应显式设 `"3"` |
| `unsafe` / `extern` | 各 1–2 处：`from_utf8_unchecked`、`extern crate serde_derive` | ✅ 都不受 2024 规则影响 |

---

## 三、实测过程与结果

### 3.1 第一级：2018 → 2021

```
cargo fix --edition        # 在 git 化副本上
→ Migrating lib/Cargo.toml from 2018 to 2021
→ Migrating raw/Cargo.toml from 2018 to 2021
```

**代码零改动**，直接编译通过。原因：本仓库没有用到 2021 才允许的写法（数组 `.into_iter()` 只有 `Vec`/`headers` 场景，闭包捕获分裂只是语义变化、不影响编译）。

### 3.2 第二级：2021 → 2024

`cargo fix --edition` 自动改了 5 个文件：

| 文件 | 改动 | 对应的 2024 变更 |
| --- | --- | --- |
| `raw/src/types/chat.rs` | 14 处 `(ref x)` → `(x)` | match ergonomics 收严（禁止在隐式借用模式下写 `ref`） |
| `lib/src/api.rs` | 2 处返回类型加 `use<Req>` | RPIT 生命周期捕获规则（2024 默认捕获所有生命期） |
| `lib/src/macros.rs` | 8 处 `$x:expr` → `$x:expr_2021` | macro `expr` 片段在 2024 里也匹配 const/`_` 表达式 |
| `raw/src/requests/_base/request_types/multipart.rs` | 9 处同上 | 同上 |
| `raw/tests/update.rs` | 1 处 | 迁移提示的顺手修复 |

合计 `5 files changed, 34 insertions(+), 34 deletions(-)`。

### 3.3 改完后的验证（edition = 2024）

| 检查 | 结果 |
| --- | --- |
| `cargo check --workspace` | 0 error，仅 1 条残留 warning（`pub use self::copy_messages::*` 未使用，迁移前就有） |
| `cargo test -p telegram-bot-raw --lib` | 4 passed |
| `cargo test -p telegram-bot --lib` | 3 passed, 1 failed（`test_proxy::test_xxx` 需要 `127.0.0.1:33210` 的本地代理，与 edition 无关） |
| `cargo test --doc -p telegram-bot` | 6 passed |
| `cargo clippy` 告警数 | 基线 175 条 → 迁移后 177 条（多出的 2 条来自验证时临时补的测试导入与 unused 提示） |

> 注意：`cargo clippy -- -D warnings` **在迁移前就已经失败**（175 条风格告警），这不是 edition 升级带来的新增负担，但会挡住 AGENTS.md 的验收要求。

---

## 四、Rust 2024 破坏性变更逐条对照

| 2024 变更 | 本仓库是否命中 | 具体位置 / 处理 |
| --- | --- | --- |
| match ergonomics 收严（`ref`/`mut` 修饰符） | ✅ 命中 | `chat.rs` 的 `MessageChat::id/title/user_name`，删掉 `ref` 即可 |
| RPIT 捕获所有生命期 | ✅ 命中 | `api.rs` 的 `send_timeout`/`send`；`cargo fix` 生成 `use<Req>`（精确捕获），手工等价写法是 `+ 'static`，但会收窄未来能力 |
| macro `expr` 片段语义变化 | ✅ 命中 | `macros.rs`、`multipart.rs`；改成 `expr_2021` 保持旧行为 |
| 临时值 drop 顺序改变（tail expression） | ⚠️ 有改变含义的 warning | `api.rs` 里 `Bytes` 析构点提前；本项目无锁、无顺序依赖，人工确认即可 |
| `gen` 成为保留字 | ❌ 无 | 全仓无 `gen` 标识符 |
| `static mut` 引用禁止 | ❌ 无 | 无 `static mut` |
| `unsafe extern` 块、`#[unsafe(no_mangle)]` | ❌ 无 | 无 extern 块、无导出符号 |
| `unsafe_op_in_unsafe_fn` 默认 warn | ❌ 无 | 无 `unsafe fn`；唯一 `unsafe` 是 `from_utf8_unchecked` |
| never type fallback 变化 | ❌ 无影响 | 无 `!` 推断相关代码 |
| `std::env::set_var` 变 unsafe | ❌ 无 | 全仓无 `set_var` |

---

## 五、需要手工做的 3 件事

**1）两个清单改 edition**

```toml
# lib/Cargo.toml 与 raw/Cargo.toml
edition = "2024"
```

实测细节：`cargo fix` 只改代码、**不会自动改 `Cargo.toml` 的 edition 字段**（它打印了 "Migrating ..." 但只改了源文件），所以这一步必须手写。

**2）workspace 根声明 resolver**

```toml
# /Cargo.toml
[workspace]
members = ["lib", "raw"]
resolver = "3"
```

不写会持续报警：`virtual workspace defaulting to resolver = "1" despite one or more workspace members being on edition 2024`。

**3）声明 MSRV**

```toml
# lib/Cargo.toml 与 raw/Cargo.toml
rust-version = "1.85"
```

同时把 `rust-toolchain` 从 `stable` 改成固定版本（例如 `1.99.0`），避免 CI 上工具链漂移。

---

## 六、迁移前必须先修的 3 个既有问题

这三个**与 edition 无关**，但会直接卡住 `cargo fix`（实测：不修就报编译错误中断）。

1. **`cargo test` 本来就编译不过**：`lib/src/connector/test_proxy.rs:40` 用了 `to_bytes` 但没导入。
   ```rust
   use hyper::body::{to_bytes, HttpBody};   // 补这一行
   ```
2. **两个示例编译失败**：`examples/features.rs` 用 `ChatFullInfo.text()`，但 `ChatFullInfo` 没有实现 `ToChatRef`；`examples/send.rs` 的 match 少了新字段（`caption`、`caption_entities`、`media_group_id`）。这也是基线状态，不是升级引入的。
3. **测试里硬编码 bot token**：`test_proxy.rs` 里有明文 token，建议改成环境变量或直接删除该用例。

> 如果暂时不想动这些，迁移时可以用 `cargo fix --edition --lib --tests --allow-dirty`（排除 examples）绕过；但 CI 里的 `cargo test` 依旧会红。

---

## 七、建议的实施步骤

**阶段 0｜修基线（0.5 天）**
修上面三个问题，补 CI：`cargo check --workspace` / `cargo test` / `cargo clippy` / `cargo semver-checks`（保证公开 API 快照不变）。

**阶段 1｜2018 → 2021（0.5 天）**
`cargo fix --edition` + 改清单。代码零改动，风险几乎为零，可以先发一版观察一个周期。此时 MSRV 不变（1.56）。

**阶段 2｜2021 → 2024（0.5–1 天）**
`cargo fix --edition --lib --tests` → 手工 3 项（edition/resolver/rust-version）→ 全量回归。MSRV 抬到 1.85，需确认下游使用方的工具链版本。

**阶段 3｜收口**
把 `docs/` 里的结论和 CI 配置一起提交；如果将来想用 `expr` 的新语义（支持 const/`_` 表达式进宏），再把 `expr_2021` 换回 `expr`。

---

## 八、风险与代价

| 风险 | 影响 | 应对 |
| --- | --- | --- |
| MSRV 抬到 1.85 | 用更老工具链的下游会编译失败 | 先确认调用方的 rustc 版本；必要时保留一个 2018 分支 |
| `resolver = "3"` 改变依赖 feature 统一规则 | 本项目依赖少、无 optional feature 交叉，影响可忽略 | 迁移后核对 `cargo tree -e features` |
| RPIT 精确捕获 `use<Req>` | 未来若要返回借用 `self` 的 future，需要显式 `use<'_>` | 属改进，不是负担；现状本来就是 `'static` |
| tail 表达式 drop 顺序变化 | 资源释放时机提前（本项目无锁、无 channel 顺序依赖） | 人工 review 那 2 处 warning |
| `expr_2021` 属过渡语法 | 长期看不够"新" | 需要时再升级到 `expr`，属独立小改动 |
| 下游数万行代码 | **不受影响**（edition 不跨 crate 传播） | 无需同步改动，只需满足 MSRV |

---

## 九、最终建议

**可以升，而且不贵**：代码改动全部机械、由官方修复器产出，人工只需 3 处清单调整；总工时约 1–2 天（含修基线与回归）。

建议顺序：**先修基线 → 2021（一个 PR）→ 2024（一个 PR）**。不建议一步跨两级直接改，因为一旦回归定位，无法区分是 2021 的闭包捕获变化还是 2024 的模式匹配变化引起的。

唯一需要业务方拍板的点：**下游是否能接受 rustc ≥ 1.85**。如果他们有老工具链（比如 1.75），就停在 2021；否则直接上 2024。

---

## 附：复现方式

```bash
# 1. 副本
rsync -a --exclude target --exclude .git /Users/whr/rust/telegram-bot/ /tmp/tb2024fix/
# 2. 修 test_proxy 的 to_bytes 导入，git init + commit
# 3. 2018 -> 2021
sed -i '' 's/edition = "2018"/edition = "2021"/' lib/Cargo.toml raw/Cargo.toml
cargo fix --edition
# 4. 2021 -> 2024
cargo fix --edition --lib --tests --allow-dirty
# 5. 手工改清单
#    edition = "2024"、workspace resolver = "3"、rust-version = "1.85"
# 6. 验证
cargo check --workspace && cargo test -p telegram-bot-raw --lib && cargo test --doc -p telegram-bot
```

---

## 实施记录（2026-12-07）：阶段 1 已完成（2018 → 2021）

实际改动 6 个文件、8 行新增 / 4 行删除：

| 文件 | 改动 |
| --- | --- |
| `Cargo.toml` | 加 `resolver = "2"`（消除虚拟工作区 resolver 警告） |
| `lib/Cargo.toml` / `raw/Cargo.toml` | `edition = "2018"` → `"2021"` |
| `lib/src/connector/test_proxy.rs` | 补 `use hyper::body::to_bytes;`（原有编译错误）；代理用例加 `#[ignore]`（需本地代理 127.0.0.1:33210） |
| `lib/examples/features.rs` | `chat.text(...)` → `chat.id().text(...)`（`ChatFullInfo` 未实现 `ToChatRef`） |
| `lib/examples/send.rs` | `MessageKind::Audio { data }` → `{ data, .. }` |

验证结果：

| 检查 | 结果 |
| --- | --- |
| `cargo check --workspace` | 0 error，仅 1 条迁移前就存在的 `unused_imports` |
| `cargo test --workspace` | lib 3 passed / 1 ignored；raw 4 passed；`raw/tests/update.rs` 4 passed；doctest 6 passed |
| `cargo clippy` | 175 条 warning，与迁移前基线完全一致（无新增） |
| `cargo clippy -- -D warnings` | 仍失败（147 条），属迁移前既有状态，需单独清理 |

注意事项：`cargo fix --edition` 在 2021 下会直接按 2024 语义改写代码（`use<Req>`、`expr_2021`、去 `ref`）。本次已回退这些改动，保持"2021 阶段零代码语义变化"，为阶段 2 留出干净的对比基线。
