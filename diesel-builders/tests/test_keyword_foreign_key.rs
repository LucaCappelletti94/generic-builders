//! Tests for foreign key accessors whose column stem is a keyword.

use diesel::{connection::SimpleConnection, prelude::*};
use diesel_builders::prelude::*;

#[derive(Debug, Clone, PartialEq, Queryable, Selectable, Identifiable, TableModel)]
#[diesel(table_name = uses)]
#[table_model(surrogate_key)]
/// Model referenced through `use_id`.
pub struct Use {
    /// Primary key.
    id: i32,
    /// Name.
    name: String,
}

#[derive(Debug, Clone, PartialEq, Queryable, Selectable, Identifiable, TableModel)]
#[diesel(table_name = generators)]
#[table_model(surrogate_key)]
/// Model referenced through `gen_id`.
pub struct Generator {
    /// Primary key.
    id: i32,
    /// Name.
    name: String,
}

#[derive(Debug, Clone, PartialEq, Queryable, Selectable, Identifiable, TableModel)]
#[diesel(table_name = functions)]
#[table_model(surrogate_key)]
#[table_model(foreign_key(use_id, (uses::id)))]
#[table_model(foreign_key(gen_id, (generators::id)))]
/// Model whose foreign key stems are a strict and an edition 2024 keyword.
pub struct Function {
    /// Primary key.
    id: i32,
    /// Foreign key to `uses`.
    use_id: i32,
    /// Foreign key to `generators`.
    gen_id: i32,
}

diesel::allow_tables_to_appear_in_same_query!(uses, generators, functions);

#[test]
fn keyword_foreign_key_accessors_fetch_the_referenced_records() {
    let mut conn = SqliteConnection::establish(":memory:").expect("in-memory SQLite connection");
    // Diesel has no DDL builder.
    conn.batch_execute(
        "CREATE TABLE uses (id INTEGER PRIMARY KEY NOT NULL, name TEXT NOT NULL);
         CREATE TABLE generators (id INTEGER PRIMARY KEY NOT NULL, name TEXT NOT NULL);
         CREATE TABLE functions (
             id INTEGER PRIMARY KEY NOT NULL,
             use_id INTEGER NOT NULL REFERENCES uses(id),
             gen_id INTEGER NOT NULL REFERENCES generators(id)
         );",
    )
    .expect("schema");

    let used = uses::table::builder().name("used").insert(&mut conn).expect("insert use");
    let generator =
        generators::table::builder().name("generator").insert(&mut conn).expect("insert generator");
    let function = functions::table::builder()
        .use_id(*used.get_column_ref::<uses::id>())
        .gen_id(*generator.get_column_ref::<generators::id>())
        .insert(&mut conn)
        .expect("insert function");

    assert_eq!(function.r#use(&mut conn).expect("fetch use"), used);
    assert_eq!(function.r#gen(&mut conn).expect("fetch generator"), generator);
}
