---
title: CLI 命令行工具指南
description: foundry 与 foundry-cli 开发者命令行工具完整参考手册。
---

Foundry 提供了功能完备的开发者命令行工具，可同时通过 `foundry` 或 `foundry-cli` 命令调用。

---

## 📦 安装方式

```bash
# 方式 1: 直接从 GitHub 仓库安装 (测试与开发阶段)
cargo install --git https://github.com/foundkit/foundry foundry_cli

# 方式 2: 本地源码编译安装
cargo install --path crates/foundry_cli
```

---

## 🛠️ 命令概览

| 命令 | 说明 |
|---|---|
| `foundry new <name> [--db <type>]` | 创建全新的独立业务应用工程 |
| `foundry system new <slug>` | 在当前工程中脚手架生成业务子系统代码骨架 |
| `foundry system list` | 扫描并列出当前工程所有已注册子系统 |
| `foundry migrate` | 执行数据库基准表与业务迁移 |
| `foundry ddl [-a/--apply]` | 自动同步补齐基建版本 DDL、更新 `.lock` 锁文件，并可选一键初始化/增量应用数据库 |
| `foundry validate` | 校验当前工程与子系统的目录结构与规范完整性 |

---

## 1. 创建独立工程: `foundry new`

创建包含标准三层架构与 Git 依赖的独立 Rust 应用：

```bash
# 标准创建 (默认使用 PostgreSQL 与 Git 依赖指向 main 分支)
foundry new my-app

# 指定特定数据库引擎创建 (postgres, mysql, mariadb, mongodb)
foundry new my-app --db mysql
foundry new my-app --db mariadb
foundry new my-app --db mongodb

# 本地源码调试创建 (指定 local path 依赖)
foundry new my-app --path /path/to/foundry/crates/foundry

# 指定特定 Git 仓库地址或分支
foundry new my-app --git https://github.com/foundkit/foundry --branch feature/next

# 指定特定 crates.io 版本
foundry new my-app --version 0.1.0
```

> **数据库配置与纯净骨架**：通过 `foundry new --db <type>` 创建工程时，框架会生成纯净代码骨架（默认不生成 `migrations/` 目录），并在 `.env` 及 `.env.example` 中预置匹配的 `DATABASE_URL` 与 `DATABASE_TYPE`。当 `AUTO_MIGRATE=true` 时，执行 `cargo run` 框架将直接通过内嵌预设 DDL 自动初始化库表、索引及超级管理员账号，无需物理 SQL 文件。若需要交由 DBA 审计或外部工具部署，可执行 `foundry ddl` 按需导出方言脚本。
>
> **可选 SMTP 邮件服务支持**：生成的 `.env` 与 `.env.example` 预置了可选的 `SMTP_HOST`、`SMTP_PORT`、`SMTP_USER`、`SMTP_PASS` 与 `SMTP_FROM` 环境变量名。若未配置 SMTP，系统将在管理员尝试开启邮箱登录、发送登录验证码或绑定邮箱时自动拦截并友好提示，确保服务运行安全可靠。


---

## 2. 业务子系统管理: `foundry system`

### 生成业务子系统骨架: `foundry system new`

在当前工程的 `src/systems/<slug>/` 下快速生成业务子系统代码骨架：

```bash
# 基础生成 (使用默认通用动态模型)
foundry system new billing --name "账单与支付中心"

# 推荐 (针对 MySQL / MariaDB)：生成专属独立物理表、业务 ORM 实体与 DDL SQL 迁移文件
foundry system new billing --with-table

# 自定义表名与目标数据库方言
foundry system new billing --with-table --table-name billing_records --db mysql

# 为所有关系型方言生成 DDL 并指定迁移目录
foundry system new billing --with-table --db all --ddl-dir migrations/
```

#### 参数详解

| 参数 | 缩写/别名 | 说明 |
|---|---|---|
| `<slug>` | - | 子系统唯一标识符（2-32 位小写字母、数字、下划线或连字符，如 `billing`, `mall_orders`） |
| `--name <NAME>` | - | 子系统中文/显示名称（默认同 slug） |
| `--with-table` | `--table`, `--with-orm` | **开启专属物理表与 ORM**：为子系统生成独立的物理数据表、强类型 Rust 实体模型、增删改查 DTO、包含**严格软删除**的业务服务以及建表 DDL SQL |
| `--table-name <NAME>` | - | 自定义物理表名（默认按约定命名为 `<slug>_items`） |
| `--db <DIALECT>` | `-d`, `--database` | 目标数据库方言（`mysql`、`mariadb`、`postgres`、`all`）。<br>💡 **默认行为**：若未显式指定，系统会自动识别项目 `.env` 的配置；若未配置则默认聚焦生成 **`mysql` 与 `mariadb`**（因为 MongoDB 原生纯 0-DDL，PostgreSQL 原生 JSONB+GIN 已良好解决 0-DDL；而 MySQL/MariaDB 单表大 JSON 存储存在性能瓶颈，最需要拆分物理表） |
| `--ddl-dir <PATH>` | - | DDL 文件输出路径（默认输出至项目的 `migrations/<dialect>/<slug>.sql`） |

#### 启用 `--with-table` 后自动生成的文件结构：

* `src/systems/billing/models/mod.rs`（强类型专属物理表 ORM Entity，预置 `id`, `system_id`, `deleted_at`, 审计字段）
* `src/systems/billing/dto/mod.rs`（类型安全请求/响应 DTO，预置 validator 校验规则）
* `src/systems/billing/logic/mod.rs`（使用 `OrmInsert`、`OrmUpdate` 实现增改查，**全面采用软删除**，无任何物理 `DELETE`）
* `src/systems/billing/controllers/mod.rs`（标准 RESTful 路由与控制器处理器）
* `src/systems/billing/mod.rs`（实现 `SubsystemModule` 特征，在 `orm_models()` 中声明代码优先 schema）
* `src/systems/billing/schema.sql`（子系统自包含的建表 SQL）
* `migrations/mysql/billing.sql` / `migrations/mariadb/billing.sql`（生成的 DDL 迁移文件，头部附带生产环境 DBA 审计与手动执行指南）
* `src/systems/billing/custom_pages/`（嵌入管理后台的专属运营前端看板）

#### 💡 开发者高频细节与后续工作流指引

1. **表名智能推断与默认规则**：
   * **未指定 `--table-name` 时**：表名默认命名为 **`{slug}_items`**，对应的 Rust 结构体命名为 **`{Slug}Item`**（例如子系统 `shop` 默认生成 `shop_items` 与 `ShopItem`）；
   * **显式指定 `--table-name <NAME>` 时**：直接使用你指定的表名（如 `--table-name shop_orders`）；且**只要传入了 `--table-name`，即便漏传 `--with-table` 参数，CLI 也会智能开启独立表生成模式**。
2. **生成的表字段是否固定？**
   * **绝不固定！** 生成的代码仅仅是开箱即用的标准起步脚手架。生成后你可以完全自由地增减字段（同步修改 `orm_models()`、`models/mod.rs` 和 `dto/mod.rs`）。
3. **多表与后期加表：不需要再次运行 CLI**：
   * 许多开发者会疑惑：*“如果一个子系统需要多张表，或者系统运行很久后需要追加新表，CLI 支持吗？”*
   * **完全不需要重新执行 CLI！** 在代码层面，`SubsystemModule::orm_models(&self) -> Vec<EntitySchema>` 返回动态数组 `Vec`：
     * **一个专题多张表**：直接在 `vec![]` 中声明多张表（如 orders, order_items, products）；
     * **后期随时加表**：系统运行数月后，直接在 `vec![]` 中追加新表。在 `AUTO_MIGRATE=true` 下，应用重新启动时会自动检测并增量创建新表，无需手工执行 DDL。

### 查看已注册子系统: `foundry system list`

扫描并列出工程内所有代码内聚子系统：

```bash
foundry system list
```

---

## 3. 数据库迁移与 DDL 生成

### 执行数据库迁移: `foundry migrate`

手动对数据库执行基准迁移与子系统增量 DDL 脚本同步：
```bash
# 执行当前项目迁移（自动读取 .env 的 DATABASE_URL 与 DATABASE_TYPE）
foundry migrate

# 显式指定连接串与方言
foundry migrate --database-url mysql://root:root@127.0.0.1:3306/foundry --database mysql

# 仅生成方言 DDL 到 migrations/ 目录，不连接数据库
foundry migrate --generate
```

> 💡 **原理与生命周期说明**：
> 1. **核心平台基准表**：`foundry migrate` 会首先执行 Rust 二进制内嵌编译的平台基准表结构（或当 `AUTO_MIGRATE=true` 时在启动时自动执行）。
> 2. **自动扫描子系统 DDL**：接着，`foundry migrate` 会自动扫描 `migrations/<dialect>/*.sql` 及 `migrations/*.sql` 中的所有增量子系统 DDL 脚本并按顺序自动执行，实现**开发阶段零手动执行、无缝热更新**。
> 3. **生产环境与 DBA 离线部署**：线上生产环境一般禁止应用程序连接账号拥有 `DDL/DROP/ALTER` 权限。开发人员只需提交 `migrations/<dialect>/<slug>.sql` 交付给 DBA 审计后手动执行即可，完全契约化隔离。
> 4. **老库平滑升级**：执行迁移时，系统会自动检测并幂等追加核心表可能缺失的 `deleted_at` 软删除列，确保老数据库平滑兼容。

### 生成与同步方言 DDL: `foundry ddl`

`foundry ddl` 是 Foundry 现代化 DDL 演进管理的核心命令。它直接从编译期二进制 SPI 存储驱动（`foundry_storage`）读取基准方言 DDL 与版本演进序列，并自动合成代码定义的 ORM 扩展模型。

同时支持通过 `foundry ddl` 或 `cargo foundry ddl` 调用。

#### 1. 零参数全自动同步机制

在项目根目录下**直接运行 `foundry ddl`，无需传递任何额外参数**：

```bash
# 零参数全自动同步（自动探测方言、补全缺失版本补丁、更新 .lock 文件）
foundry ddl

# 亦可使用 Cargo 子命令方式调用
cargo foundry ddl
```

**运行逻辑与特性**：
- **方言智能自动识别**：无需传递 `-d` / `--db`，系统按优先级自动推导方言：
  1. 显式命令行参数 `-d <dialect>`；
  2. 当前项目 `.env` 中的 `DATABASE_TYPE`；
  3. 当前项目 `.env` 中的 `DATABASE_URL`（如 `mysql://` 推导为 MySQL，`postgres://` 推导为 PostgreSQL，`mariadb://` 推导为 MariaDB，`mongodb://` 推导为 MongoDB）；
  4. 现有迁移目录中的 `.lock` 锁文件；
  5. 默认回退到 PostgreSQL。
- **缺失版本智能补全与自愈 (Vendor-like Rehydration & Self-healing)**：自动比对基建代码中定义的所有演进版本（如 `v0.1.0`、`v0.2.0`、`v0.3.0` 等）。
  - **按需补齐**：仅对当前环境缺失的 DDL 补丁（如 `versions/0003_*.sql`）执行创建，原本已存在的文件原样保留、绝不重复覆盖或修改。
  - **Vendor 模式自愈**：如同现代包管理器（如 Composer `vendor/` 或 Cargo `target/`）的自愈理念，下游开发者即便误删或刻意清空了某些历史补丁文件或 `.lock` 文件，再次执行 `foundry ddl`（或 `foundry ddl -a`、`foundry ddl --upgrade`、`foundry migrate`），系统均会自动检测并无损还原缺失的全部基建 DDL 文件。
  - **强制刷新选项 (`--force` / `-f`)**：若需强制以编译期定义的最新内容完全覆盖重写本地迁移文件，只需追加 `-f` 参数：
    ```bash
    foundry ddl -f
    # 或完整形式
    foundry ddl --force
    ```
- **完整基准文件同步**：在目标目录（默认 `migrations/`）保证包含完整的初始化基准文件 `init.sql`（MongoDB 为 `init.js`）以及详尽的生产最小权限安全指南 `README.md`。

#### 2. DDL 版本锁文件 (`.lock`)

每次执行 `foundry ddl` 时，系统都会在 DDL 目录生成或更新 `.lock` 锁文件（如 `migrations/.lock`）：

```json
{
  "version_code": 3,
  "version": "v0.3.0",
  "dialect": "mysql",
  "updated_at": "2026-11-04T16:53:32.274666165+00:00"
}
```

- **`version_code`**：标记当前基建代码所对应的版本序号（如 `3` 代表基建第 3 个数据库版本）。
- **`version`**：对应的语义化版本号（如 `v0.3.0`）。
- **`dialect`**：数据库方言（如 `mysql`, `postgres`, `mariadb`, `mongodb`）。
- **`updated_at`**：ISO-8601 UTC 时间戳。

该锁文件不仅为团队协作与 CI/CD 流水线提供了不可篡改的版本标识，也是一键数据库迁移命令判定待执行补丁的重要依据。

#### 3. 升降级平滑处理与文件保护原则 (Downgrade Safety)

在敏捷开发与版本迭代过程中，基建代码可能升级或降级：
- **基建升级**（如从版本 1 升级到版本 5）：执行 `foundry ddl` 将自动创建补全 `0002`～`0005` 补丁，并把 `.lock` 中的 `version_code` 更新为 `5`。
- **基建降级**（如从版本 5 回滚到版本 3）：再次执行 `foundry ddl` 时，系统将 `.lock` 中的 `version_code` 安全回滚为 `3`。**同时，原本已经生成的 `0004` 与 `0005` 文件严格保留、绝不删除**。终端会输出友好提示：
  ```text
  ℹ️ Preserved 2 extra/future DDL file(s) beyond current framework version:
    • 0004_v0.4.0_future_patch.sql (preserved)
    • 0005_v0.5.0_future_patch.sql (preserved)
  ```
- **职责清晰**：已生成的补丁文件不丢，由开发者自主决定如何执行数据库层面的回滚动作与成本把控。

#### 4. 开发环境一键初始化与自动迁移: `foundry ddl -a` (`--apply`)

针对开发与联调环境，提供一键初始化与版本迁移功能：

```bash
# 一键同步 DDL 并应用到本地开发数据库（自动连接 .env 配置的库）
foundry ddl -a

# 完整参数等价形式
foundry ddl --apply
cargo foundry ddl --apply
```

- **全新数据库一键建库与初始化**：当连接的是空库或库尚不存在时，系统自动完成建库（PostgreSQL、MySQL、MariaDB、MongoDB 均支持自动建库建集合），并从 Sequence 1 开始按顺序执行全部补丁，在 `_foundry_migrations` 自动记录。
- **增量版本安全升级**：当数据库已处于某一历史版本时，系统依据 `.lock` 中的目标版本，仅执行未应用过的增量补丁，已应用的补丁自动跳过。
- **完全幂等**：若数据库已达到目标版本，命令直接提示：
  ```text
  ✅ Database schema is already up to date (versionCode: 3). No migrations needed.
  ```

#### 5. 基建 DDL 与应用业务 DDL 解耦实践

Foundry 推荐基建与业务解耦的现代化数据库管理模式：
1. **基建代码独立负责框架级 DDL**：基建版本演进时所涉及的核心表、元数据表、配置表变更，由框架内置并在 `migrations/`（或 `migrations/foundry/`）中通过版本链与 `.lock` 全生命周期维护。
2. **应用业务自身 DDL 完全自主**：下游开发者针对自身业务新增的物理表或迁移脚本，由开发者自主编写与执行，基建代码绝不侵入、干涉或删除下游业务的 DDL。

#### 常用高级参数：

```bash
# 显式指定数据库方言
foundry ddl --db mysql
foundry ddl --db postgres
foundry ddl --db mariadb
foundry ddl --db mongodb

# 导出到特定文件或标准输出 (stdout)
foundry ddl --db mysql -o -
foundry ddl --db postgres -o deploy/init.sql

# 指定输出目录（如使用独立目录）
foundry ddl --dir migrations/foundry

# 强制完全重新生成（覆盖重置本地所有文件）
foundry ddl -f
# 或
foundry ddl --force
```

#### Code-First ORM 架构与代码级 DDL 机制

Foundry 采用 **ORM 优先 (ORM-First, Prisma 风格)** 的现代化架构。对于支持关系型 ORM 的数据库（PostgreSQL, MySQL, MariaDB），`foundry migrate` 与 `foundry ddl` 均直接从二进制代码中的 ORM 模型编译生成 DDL：

1. **子系统代码级 ORM 模型声明（Prisma 风格，推荐）**：
   在实现 `SubsystemModule` 特征时，重写 `orm_models` 方法返回实体 Schema 定义：
   ```rust
   impl SubsystemModule for BillingSubsystem {
       fn slug(&self) -> &'static str { "billing" }
       fn display_name(&self) -> &'static str { "计费中心" }
       fn register_routes(&self, router: Router) -> Router { router }

       // 在代码中声明子系统 ORM 模型（类似 Prisma Schema）
       fn orm_models(&self) -> Vec<EntitySchema> {
           vec![
               EntitySchema::new("billing_invoices")
                   .column(ColumnDef::bigint("id").primary_key().auto_increment())
                   .column(ColumnDef::varchar("system_id", 32).not_null())
                   .column(ColumnDef::varchar("invoice_no", 64).not_null().unique())
                   .column(ColumnDef::decimal("amount", 10, 2).not_null())
                   .column(ColumnDef::varchar("status", 24).not_null())
                   .column(ColumnDef::datetime("created_at").default_current_timestamp())
                   .index(IndexDef::new("idx_invoices_sys", &["system_id"]))
           ]
       }
   }
   ```
   当通过 `app.register_subsystem(BillingSubsystem)` 注册时，框架自动收集这些 ORM 模型。
   执行 `foundry ddl --db postgres`（或 `mysql` / `mariadb`）以及执行迁移时，所有核心表与子系统 ORM 表将自动编译并同步！

2. **封装的 ORM 增删改查 (CRUD Query Builder)**：
   业务逻辑层读写数据库时，使用类型安全的 ORM 构建器执行 CRUD，无需手写 SQL 字符串，自动适配方言参数：
   ```rust
   // ORM Insert
   let (sql, binds) = OrmInsert::into_table("billing_invoices")
       .value("system_id", "billing")
       .value("invoice_no", "INV-001")
       .value("amount", 99.0)
       .to_sql(Dialect::Postgres);

   // ORM Select
   let (sql, binds) = OrmSelect::from_table("billing_invoices")
       .where_eq("system_id", "billing")
       .limit(10)
       .to_sql(Dialect::Postgres);
   ```

3. **原生 SQL 与特殊脚本逃生机制 (Fallback)**：
   若特定数据库无关系型 ORM（如 MongoDB），或需要特殊触发器、自定义扩展，可使用 `migration_ddl`：
   ```rust
   fn migration_ddl(&self, db_type: &str) -> Option<String> {
       match db_type {
           "postgres" => Some("CREATE INDEX IF NOT EXISTS idx_custom ON ...;".into()),
           _ => None,
       }
   }
   ```

4. **自定义数据库驱动扩展 (StorageDriverProvider)**：
   若需接入全新的数据库引擎（如 SQLite、CockroachDB 等），只需实现 `StorageDriverProvider`（实现 `get_baseline_ddl()`、`create_engines()` 与 `run_migrations()`），并通过 `foundry_storage::register_storage_provider(Arc::new(MyCustomProvider))` 注入二进制 SPI 注册表。

---

## 4. 项目校验: `foundry validate`

检测当前工程结构与已注册子系统元数据是否规范：

```bash
foundry validate
```

---

## 5. 后台管理员与权限管控说明

Foundry 遵循职责分离的最佳实践原则：
* **CLI 聚焦研发工具链**：专注于项目创建、代码骨架生成、数据库迁移与工程校验。
* **Web 后台负责运行期运维**：管理员账号的增删、角色分配（`super_admin` / `admin` / `topic_admin`）以及密码重置已全面内置在开箱即用的 React 管理后台（`/admin`）中。
* 系统初始化时会自动创建默认初始超管（`admin / admin123456`），后续运维直接登录后台进行可视化安全管理，无需通过终端明文传递敏感凭据。
