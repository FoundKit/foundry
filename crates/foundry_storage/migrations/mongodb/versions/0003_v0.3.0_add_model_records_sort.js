// ============================================================================
// Foundry Migration: v0.3.0_add_model_records_sort (MongoDB)
// Upstream Framework: Foundry v0.3.0
// Target Engine: MongoDB 6.0+ / 7.0+ / 8.0+
// Description: Add default sort field and optimized compound index on model_records
// ============================================================================

db.model_records.updateMany(
    { sort: { $exists: false } },
    { $set: { sort: 255 } }
);

db.model_records.createIndex(
    { system_id: 1, model_slug: 1, sort: 1, id: -1 },
    { name: "idx_model_records_sort_lookup" }
);

// Register migration metadata
if (!db.getCollectionNames().includes("_foundry_migrations")) {
    db.createCollection("_foundry_migrations");
}
db._foundry_migrations.updateOne(
    { sequence: 3 },
    {
        $set: {
            sequence: 3,
            version: "v0.3.0",
            name: "add_model_records_sort",
            applied_at: new Date()
        }
    },
    { upsert: true }
);
