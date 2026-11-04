/// Sequential versioned migration items for database schema evolution
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationItem {
    pub sequence: u32,
    pub version: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub filename: &'static str,
    pub sql: &'static str,
}

/// Returns the ordered sequence of migrations for MySQL
pub fn mysql_migrations() -> Vec<MigrationItem> {
    vec![
        MigrationItem {
            sequence: 1,
            version: "v0.1.0",
            name: "baseline",
            description: "Core platform tables (systems, configs, models, fields, records, admins, audit_logs)",
            filename: "0001_v0.1.0_baseline.sql",
            sql: include_str!("../migrations/mysql/versions/0001_v0.1.0_baseline.sql"),
        },
        MigrationItem {
            sequence: 2,
            version: "v0.2.0",
            name: "add_applications",
            description: "Add applications table for client application authentication and scoped API RBAC",
            filename: "0002_v0.2.0_add_applications.sql",
            sql: include_str!("../migrations/mysql/versions/0002_v0.2.0_add_applications.sql"),
        },
        MigrationItem {
            sequence: 3,
            version: "v0.3.0",
            name: "add_model_records_sort",
            description: "Add sort column and optimized covering index on model_records",
            filename: "0003_v0.3.0_add_model_records_sort.sql",
            sql: include_str!(
                "../migrations/mysql/versions/0003_v0.3.0_add_model_records_sort.sql"
            ),
        },
    ]
}

/// Returns the ordered sequence of migrations for PostgreSQL
pub fn postgres_migrations() -> Vec<MigrationItem> {
    vec![
        MigrationItem {
            sequence: 1,
            version: "v0.1.0",
            name: "baseline",
            description: "Core platform tables (systems, configs, models, fields, records, admins, audit_logs)",
            filename: "0001_v0.1.0_baseline.sql",
            sql: include_str!("../migrations/postgres/versions/0001_v0.1.0_baseline.sql"),
        },
        MigrationItem {
            sequence: 2,
            version: "v0.2.0",
            name: "add_applications",
            description: "Add applications table for client application authentication and scoped API RBAC",
            filename: "0002_v0.2.0_add_applications.sql",
            sql: include_str!("../migrations/postgres/versions/0002_v0.2.0_add_applications.sql"),
        },
        MigrationItem {
            sequence: 3,
            version: "v0.3.0",
            name: "add_model_records_sort",
            description: "Add sort column and optimized covering index on model_records",
            filename: "0003_v0.3.0_add_model_records_sort.sql",
            sql: include_str!(
                "../migrations/postgres/versions/0003_v0.3.0_add_model_records_sort.sql"
            ),
        },
    ]
}

/// Returns the ordered sequence of migrations for MariaDB
pub fn mariadb_migrations() -> Vec<MigrationItem> {
    vec![
        MigrationItem {
            sequence: 1,
            version: "v0.1.0",
            name: "baseline",
            description: "Core platform tables (systems, configs, models, fields, records, admins, audit_logs)",
            filename: "0001_v0.1.0_baseline.sql",
            sql: include_str!("../migrations/mariadb/versions/0001_v0.1.0_baseline.sql"),
        },
        MigrationItem {
            sequence: 2,
            version: "v0.2.0",
            name: "add_applications",
            description: "Add applications table for client application authentication and scoped API RBAC",
            filename: "0002_v0.2.0_add_applications.sql",
            sql: include_str!("../migrations/mariadb/versions/0002_v0.2.0_add_applications.sql"),
        },
        MigrationItem {
            sequence: 3,
            version: "v0.3.0",
            name: "add_model_records_sort",
            description: "Add sort column and optimized covering index on model_records",
            filename: "0003_v0.3.0_add_model_records_sort.sql",
            sql: include_str!(
                "../migrations/mariadb/versions/0003_v0.3.0_add_model_records_sort.sql"
            ),
        },
    ]
}

/// Returns the ordered sequence of migrations for MongoDB
pub fn mongodb_migrations() -> Vec<MigrationItem> {
    vec![
        MigrationItem {
            sequence: 1,
            version: "v0.1.0",
            name: "baseline",
            description: "Core platform collections and indexes",
            filename: "0001_v0.1.0_baseline.js",
            sql: include_str!("../migrations/mongodb/versions/0001_v0.1.0_baseline.js"),
        },
        MigrationItem {
            sequence: 2,
            version: "v0.2.0",
            name: "add_applications",
            description: "Add applications collection and indexes for client application authentication",
            filename: "0002_v0.2.0_add_applications.js",
            sql: include_str!("../migrations/mongodb/versions/0002_v0.2.0_add_applications.js"),
        },
        MigrationItem {
            sequence: 3,
            version: "v0.3.0",
            name: "add_model_records_sort",
            description: "Add sort field and compound index to model_records",
            filename: "0003_v0.3.0_add_model_records_sort.js",
            sql: include_str!(
                "../migrations/mongodb/versions/0003_v0.3.0_add_model_records_sort.js"
            ),
        },
    ]
}

/// Returns migrations for the given dialect string
pub fn get_migrations_for_dialect(dialect: &str) -> Vec<MigrationItem> {
    match dialect.to_ascii_lowercase().as_str() {
        "mysql" => mysql_migrations(),
        "mariadb" => mariadb_migrations(),
        "mongodb" => mongodb_migrations(),
        _ => postgres_migrations(),
    }
}
