---
title: CLI Tooling Reference
description: Complete command-line interface reference for foundry and foundry-cli developer tooling.
---

Foundry provides a comprehensive command-line tool available as both `foundry` and `foundry-cli`.

---

## 📦 Installation

```bash
# Option 1: Install directly from GitHub repository (Pre-release)
cargo install --git https://github.com/foundkit/foundry foundry_cli

# Option 2: Install from local cloned repository
cargo install --path crates/foundry_cli
```

---

## 🛠️ Commands Overview

| Command | Description |
|---|---|
| `foundry new <name> [--db <type>]` | Scaffold a brand new standalone application project |
| `foundry system new <slug>` | Scaffold a new business subsystem code skeleton within current application |
| `foundry system list` | List all discovered subsystems in current project |
| `foundry migrate` | Apply baseline schema and project migrations |
| `foundry ddl [-a/--apply]` | Synchronize framework DDLs, update `.lock`, and optionally apply migrations |
| `foundry validate` | Validate application structure, subsystems, and standards |

---

## 1. Project Scaffolding: `foundry new`

Creates a complete standalone Rust backend application.

```bash
# Standard project creation (defaults to PostgreSQL and Git dependency on main branch)
foundry new my-app

# Scaffold with a specific database engine (postgres, mysql, mariadb, mongodb)
foundry new my-app --db mysql
foundry new my-app --db mariadb
foundry new my-app --db mongodb

# Create with specific local path (for monorepos or local framework development)
foundry new my-app --path /path/to/foundry/crates/foundry

# Create pointing to specific git branch or tag
foundry new my-app --git https://github.com/foundkit/foundry --branch feature/next

# Create pinned to a specific crates.io version
foundry new my-app --version 0.1.0
```

> **Database Configuration & Clean Skeleton**: Projects generated with `foundry new --db <type>` create a clean project skeleton (without creating a `migrations/` directory by default), setting `DATABASE_URL` and `DATABASE_TYPE` in `.env` and `.env.example`. When `AUTO_MIGRATE=true`, running `cargo run` automatically uses compile-time embedded DDL to initialize schemas, indexes, and the default superadmin without needing physical SQL files. When DBA auditing or external tools are used, run `foundry ddl` to export dialect migration scripts.
>
> **Optional SMTP Email Service**: The generated `.env` and `.env.example` pre-populate optional `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASS`, and `SMTP_FROM` variables. If SMTP is unconfigured, email-related functions (such as verification code login and email binding) are safely intercepted and prevented from failing silently.


---

## 2. Subsystem Management: `foundry system`

### Scaffolding a Subsystem: `foundry system new`

Scaffolds a new self-contained business domain directory inside `src/systems/<slug>/`:

```bash
# Basic scaffolding (using universal dynamic model)
foundry system new billing --name "Billing & Payments"

# Recommended (for MySQL / MariaDB): Generate dedicated physical table, typed ORM models, and DDL SQL
foundry system new billing --with-table

# Custom table name and target dialect
foundry system new billing --with-table --table-name billing_records --db mysql

# Generate DDL for all relational dialects with custom output directory
foundry system new billing --with-table --db all --ddl-dir migrations/
```

#### CLI Options

| Option | Shorthand/Alias | Description |
|---|---|---|
| `<slug>` | - | Unique subsystem slug (2-32 lowercase alphanumeric characters, underscores, or hyphens, e.g. `billing`, `mall_orders`) |
| `--name <NAME>` | - | Subsystem display name (defaults to slug) |
| `--with-table` | `--table`, `--with-orm` | **Enable Dedicated Table & ORM**: Generates an independent physical table, typed Rust entity models, CRUD DTOs, business service with **strict soft delete**, and DDL SQL migration scripts |
| `--table-name <NAME>` | - | Custom physical table name (defaults to `<slug>_items`) |
| `--db <DIALECT>` | `-d`, `--database` | Target database dialect (`mysql`, `mariadb`, `postgres`, `all`).<br>💡 **Default Behavior**: If omitted, auto-detects from `.env`; defaults to **`mysql` and `mariadb`** (since MongoDB is naturally schemaless 0-DDL, and PostgreSQL natively supports 0-DDL via JSONB+GIN; whereas MySQL/MariaDB single-table large JSON incurs performance penalties and benefits most from physical table separation) |
| `--ddl-dir <PATH>` | - | Output directory for generated DDL migration files (defaults to `migrations/<dialect>/<slug>.sql`) |

#### Generated Structure with `--with-table`:

* `src/systems/billing/models/mod.rs` (Typed physical table ORM Entity with `id`, `system_id`, `deleted_at`, audit fields)
* `src/systems/billing/dto/mod.rs` (Type-safe request/response DTOs with validation rules)
* `src/systems/billing/logic/mod.rs` (Domain CRUD logic using `OrmInsert` and `OrmUpdate`, **strictly using soft delete** with zero physical `DELETE`)
* `src/systems/billing/controllers/mod.rs` (Standard Axum RESTful route handlers)
* `src/systems/billing/mod.rs` (Implements `SubsystemModule` and declares code-first schema in `orm_models()`)
* `src/systems/billing/schema.sql` (Self-contained subsystem DDL SQL)
* `migrations/mysql/billing.sql` / `migrations/mariadb/billing.sql` (Exported DDL migration scripts with production DBA instructions)
* `src/systems/billing/custom_pages/` (Custom admin UI views)

#### 💡 Developer FAQs & Post-Scaffold Workflow

1. **Table Naming Rules**:
   * **When `--table-name` is omitted**: Defaults to **`{slug}_items`**, and the typed Rust struct defaults to **`{Slug}Item`** (e.g. subsystem `shop` defaults to `shop_items` and `ShopItem`);
   * **When `--table-name <NAME>` is specified**: Uses your exact table name (e.g. `--table-name shop_orders`); **specifying `--table-name` automatically implies `--with-table`**, even if omitted.
2. **Are generated fields fixed?**
   * **Never fixed!** The generated fields (`title`, `content`) are purely an initial scaffold. You can freely add or remove fields across `orm_models()`, `models/mod.rs`, and `dto/mod.rs`.
3. **Multiple Tables & Post-Launch Additions**:
   * Developers often ask: *“What if a subsystem needs multiple tables, or needs a new table months after launch?”*
   * **No need to re-run the CLI!** In code, `SubsystemModule::orm_models(&self) -> Vec<EntitySchema>` returns a dynamic `Vec`:
     * **Multiple tables**: Simply declare multiple `EntitySchema` definitions in `vec![]` (e.g. orders, order_items, products);
     * **Adding tables later**: Simply append a new `EntitySchema` to `vec![]`. With `AUTO_MIGRATE=true`, the server automatically creates missing tables upon startup without manual DDL executions.

### Listing Subsystems: `foundry system list`

Scans and lists all registered subsystems:

```bash
foundry system list
```

---

## 3. Database Migrations & DDL Generation

### Running Database Migrations: `foundry migrate`

Applies baseline platform migrations and automatically synchronizes subsystem DDL scripts:

```bash
# Migrate current project (auto-detects DATABASE_URL and DATABASE_TYPE from .env)
foundry migrate

# Explicit connection string and database type
foundry migrate --database-url mysql://root:root@127.0.0.1:3306/foundry --database mysql

# Generate dialect DDL into migrations/ without connecting to database
foundry migrate --generate
```

> 💡 **Lifecycle & Production Deployment**:
> 1. **Core Platform Baseline**: `foundry migrate` runs the compile-time embedded platform baseline schema (or at startup when `AUTO_MIGRATE=true`).
> 2. **Subsystem DDL Auto-Sync**: In development, `foundry migrate` automatically scans and applies all subsystem scripts in `migrations/<dialect>/*.sql` sequentially.
> 3. **Production DBA Execution**: In production where app database accounts lack DDL privileges, DBAs can audit and manually execute the generated `migrations/<dialect>/<slug>.sql` scripts offline.
> 4. **Graceful Schema Upgrade**: During migration, the engine idempotently ensures the `deleted_at` soft-delete column exists on all legacy tables.

### Synchronizing Dialect DDL: `foundry ddl`

`foundry ddl` is Foundry's unified schema synchronizer and migration manager. It directly inspects binary compile-time SPI storage providers (`foundry_storage`) to resolve the sequential upgrade chain and synthesize code-defined ORM schemas.

Can be invoked as either `foundry ddl` or `cargo foundry ddl`.

#### 1. Zero-Parameter Automatic Synchronization

Run `foundry ddl` directly in the project root without any flags:

```bash
# Zero-parameter automatic synchronization (auto-detects dialect, fills missing patches, updates .lock)
foundry ddl

# Also supported via cargo subcommand
cargo foundry ddl
```

**Workflow & Behaviors**:
- **Automatic Dialect Inference**: You don't need to specify `-d` or `--from`. The dialect is resolved in priority:
  1. Explicit CLI argument `-d <dialect>` / `--db <dialect>`;
  2. `DATABASE_TYPE` in `.env`;
  3. Protocol of `DATABASE_URL` in `.env` (e.g. `mysql://` $\rightarrow$ MySQL, `postgres://` $\rightarrow$ PostgreSQL, `mariadb://` $\rightarrow$ MariaDB, `mongodb://` $\rightarrow$ MongoDB);
  4. Existing `.lock` file in migration directories;
  5. Default fallback to PostgreSQL.
- **Smart Missing-Patch Completion & Vendor-like Self-healing**: Automatically inspects all migration versions defined in the framework (e.g. `v0.1.0`, `v0.2.0`, `v0.3.0`, etc.).
  - **On-Demand Completion**: Only creates missing sequential patches (e.g. `versions/0003_*.sql`), leaving existing migration files untouched.
  - **Vendor-like Self-healing**: Similar to package managers like Composer (`vendor/`) or Cargo (`target/`), if downstream developers accidentally delete or clear migration patches or `.lock`, executing `foundry ddl` (or `foundry ddl -a`, `foundry ddl --upgrade`, `foundry migrate`) immediately restores all missing framework DDL files without data loss.
  - **Force Refresh (`--force` / `-f`)**: If you need to completely overwrite and refresh local migration files from compile-time definitions:
    ```bash
    foundry ddl -f
    # or
    foundry ddl --force
    ```
- **Complete Baseline & Security Guide**: Ensures the target directory (`migrations/`) includes the comprehensive initial baseline (`init.sql` / `init.js`) and a security best-practice guide `README.md`.

#### 2. DDL Lock File (`.lock`)

Each time `foundry ddl` executes, it generates or updates a `.lock` file in the DDL directory (e.g. `migrations/.lock`):

```json
{
  "version_code": 3,
  "version": "v0.3.0",
  "dialect": "mysql",
  "updated_at": "2026-11-04T16:53:32.274666165+00:00"
}
```

- **`version_code`**: Integer representing the framework's current DDL sequence (e.g. `3`).
- **`version`**: Semantic version string (e.g. `v0.3.0`).
- **`dialect`**: Database dialect (e.g. `mysql`, `postgres`, `mariadb`, `mongodb`).
- **`updated_at`**: UTC timestamp in ISO-8601 format.

This lock file serves as an immutable version marker for CI/CD pipelines and provides the target version boundary for development database migrations.

#### 3. Upgrade & Downgrade Safety (File Preservation)

- **Framework Upgrade** (e.g. from version 1 to 5): Running `foundry ddl` automatically scaffolds missing sequential patches `0002` through `0005` and updates `version_code = 5` in `.lock`.
- **Framework Downgrade** (e.g. from version 5 back to 3): Running `foundry ddl` marks `version_code = 3` in `.lock`. **Already generated patches (`0004` and `0005`) are strictly preserved and never deleted**. The terminal reports:
  ```text
  ℹ️ Preserved 2 extra/future DDL file(s) beyond current framework version:
    • 0004_v0.4.0_future_patch.sql (preserved)
    • 0005_v0.5.0_future_patch.sql (preserved)
  ```
- **Clear Responsibility**: No files are lost. Developers retain full control over when and how database-level rollbacks are handled.

#### 4. Development One-Command Migration: `foundry ddl -a` (`--apply`)

For local development and staging environments, `foundry ddl` provides one-command database initialization and migration:

```bash
# Synchronize DDLs and apply pending migrations to dev database
foundry ddl -a

# Long-form equivalent
foundry ddl --apply
cargo foundry ddl --apply
```

- **Automatic Database Creation**: If connecting to a fresh or non-existent database, the engine automatically creates the database (supported on PostgreSQL, MySQL, MariaDB, and MongoDB) and executes all sequential migrations from baseline up to `version_code`.
- **Incremental Application**: For existing databases, the engine checks `_foundry_migrations` and only applies migrations that have not yet been executed.
- **Idempotency**: If the database is already up to date, it exits cleanly:
  ```text
  ✅ Database schema is already up to date (versionCode: 3). No migrations needed.
  ```

#### 5. Decoupling Framework DDLs from Application DDLs

Foundry strictly separates framework infrastructure from downstream business schemas:
1. **Framework DDL**: The core tables, metadata models, and system configuration schemas are managed by the framework and synchronized through `migrations/versions/` (or `migrations/foundry/`) with `.lock`.
2. **Application DDL**: Downstream application developers maintain independent DDLs for custom tables, executing and migrating them at their own pace without interference from the framework.

#### Advanced CLI Options:

```bash
# Explicit engine selection
foundry ddl --db mysql
foundry ddl --db postgres
foundry ddl --db mariadb
foundry ddl --db mongodb

# Output to stdout or custom file
foundry ddl --db mysql -o -
foundry ddl --db postgres -o deploy/init.sql

# Override target directory
foundry ddl --dir migrations/foundry

# Force complete re-generation (overwrite local files)
foundry ddl -f
# or
foundry ddl --force
```

#### Code-First ORM Architecture & Schema Compilation

Foundry adopts an **ORM-First (Prisma-like)** architecture. For databases supporting relational ORM (PostgreSQL, MySQL, MariaDB), both `foundry migrate` and `foundry ddl` compile directly from code-defined ORM schemas into dialect DDL:

1. **Subsystem In-Code ORM Schema Definition (Prisma-like, Recommended)**:
   Implement `orm_models` on `SubsystemModule` to declare strongly-typed entity schemas:
   ```rust
   impl SubsystemModule for BillingSubsystem {
       fn slug(&self) -> &'static str { "billing" }
       fn display_name(&self) -> &'static str { "Billing Center" }
       fn register_routes(&self, router: Router) -> Router { router }

       // Declare ORM models in code (Prisma-like)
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
   When registered via `app.register_subsystem(BillingSubsystem)`, the framework collects these ORM models. Running `foundry ddl --db postgres` (or `mysql` / `mariadb`) or running migrations will automatically compile and synchronize your subsystem tables alongside core platform tables!

2. **Encapsulated ORM CRUD Query Builder**:
   Business services perform database operations using the type-safe ORM query builder without manually writing SQL strings:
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

3. **Raw SQL & Script Escape Hatch (Fallback)**:
   For databases without relational ORM (e.g. MongoDB) or specialized custom SQL (triggers, extensions), use `migration_ddl`:
   ```rust
   fn migration_ddl(&self, db_type: &str) -> Option<String> {
       match db_type {
           "postgres" => Some("CREATE INDEX IF NOT EXISTS idx_custom ON ...;".into()),
           _ => None,
       }
   }
   ```

4. **Custom Database Storage Provider (StorageDriverProvider)**:
   To support new database engines (such as SQLite or CockroachDB), implement `StorageDriverProvider` (implementing `get_baseline_ddl()`, `create_engines()`, and `run_migrations()`) and inject it into the runtime via `foundry_storage::register_storage_provider(Arc::new(MyCustomProvider))`.

---

## 4. Validation: `foundry validate`

Verifies that the current project contains valid subsystem modules and structure:

```bash
foundry validate
```

---

## 5. Administrator & IAM Operations

Following best practices for separation of concerns:
* **CLI focuses on developer tooling**: Project scaffolding, subsystem generation, migration execution, and structure validation.
* **Web Admin UI manages runtime IAM**: Administrator account creation, role assignment (`super_admin` / `admin` / `topic_admin`), and password resetting are handled directly in the built-in React Admin Dashboard (`/admin/`).
* Projects initialize with a default superadmin account (`admin / admin123456`) upon startup. Operators manage accounts securely through the Web UI without passing plain-text credentials over CLI terminals.
