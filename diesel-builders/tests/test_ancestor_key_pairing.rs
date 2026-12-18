//! A descendant's key references its ancestor's key by position.

use diesel_builders::{GetColumn, IterForeignKeyExt, prelude::*};

#[derive(Debug, Clone, PartialEq, Queryable, Selectable, Identifiable, TableModel)]
#[diesel(table_name = keyed_parents, primary_key(namespace_id, id))]
/// A composite-key parent.
pub struct KeyedParent {
    /// Namespace of the parent.
    namespace_id: i32,
    /// Identifier of the parent within its namespace.
    id: i32,
    /// Parent label.
    name: String,
}

#[derive(Debug, Clone, PartialEq, Queryable, Selectable, Identifiable, TableModel)]
#[diesel(table_name = keyed_children, primary_key(parent_namespace_id, parent_id))]
#[table_model(ancestors(keyed_parents))]
/// A descendant keyed by columns named apart from its parent's.
pub struct KeyedChild {
    /// Namespace of the extended parent.
    parent_namespace_id: i32,
    /// Identifier of the extended parent.
    parent_id: i32,
    /// Child label.
    note: String,
}

impl GetColumn<keyed_parents::namespace_id> for KeyedChild {
    fn get_column_ref(&self) -> &i32 {
        &self.parent_namespace_id
    }
}

impl GetColumn<keyed_parents::id> for KeyedChild {
    fn get_column_ref(&self) -> &i32 {
        &self.parent_id
    }
}

#[derive(Debug, Clone, PartialEq, Queryable, Selectable, Identifiable, TableModel)]
#[diesel(table_name = linked_children, primary_key(namespace_id, id))]
#[table_model(ancestors(keyed_parents))]
#[table_model(foreign_key((namespace_id, linked_id), (keyed_parents::namespace_id, keyed_parents::id)))]
/// A descendant keyed like its parent, also referencing another parent.
pub struct LinkedChild {
    /// Namespace of the extended parent.
    namespace_id: i32,
    /// Identifier of the extended parent.
    id: i32,
    /// Identifier of the linked parent.
    linked_id: i32,
}

diesel::allow_tables_to_appear_in_same_query!(keyed_parents, keyed_children);
diesel::allow_tables_to_appear_in_same_query!(keyed_parents, linked_children);

#[test]
fn test_ancestor_key_shares_explicit_foreign_key_group() {
    assert_eq!(
        LinkedChild::iter_foreign_key_columns::<(keyed_parents::namespace_id, keyed_parents::id)>()
            .collect::<Vec<_>>(),
        vec![
            (linked_children::namespace_id.into(), (linked_children::id.into(),)),
            (linked_children::namespace_id.into(), (linked_children::linked_id.into(),)),
        ]
    );
}

#[test]
fn test_renamed_ancestor_key() -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = SqliteConnection::establish(":memory:")?;
    for statement in [
        "PRAGMA foreign_keys=ON",
        "CREATE TABLE keyed_parents(namespace_id INTEGER NOT NULL, id INTEGER NOT NULL, name TEXT NOT NULL, PRIMARY KEY(namespace_id, id))",
        "CREATE TABLE keyed_children(parent_namespace_id INTEGER NOT NULL, parent_id INTEGER NOT NULL, note TEXT NOT NULL, PRIMARY KEY(parent_namespace_id, parent_id), FOREIGN KEY(parent_namespace_id, parent_id) REFERENCES keyed_parents(namespace_id, id))",
    ] {
        diesel::sql_query(statement).execute(&mut conn)?;
    }

    let child = SetKeyedParentId::id(
        SetKeyedParentNamespaceId::namespace_id(keyed_children::table::builder(), 7),
        11,
    )
    .name("Parent")
    .note("Child")
    .insert(&mut conn)?;
    assert_eq!(child.id(), (&7, &11));
    let parent: KeyedParent = child.ancestor(&mut conn)?;
    assert_eq!((parent.id(), parent.name().as_str()), ((&7, &11), "Parent"));

    assert_eq!(
        KeyedChild::iter_foreign_key_columns::<(keyed_parents::namespace_id, keyed_parents::id)>()
            .collect::<Vec<_>>(),
        vec![(keyed_children::parent_namespace_id.into(), (keyed_children::parent_id.into(),))]
    );
    assert!(
        child
            .iter_match_full::<(keyed_parents::namespace_id, keyed_parents::id)>()
            .eq(std::iter::once((&7, (&11,))))
    );
    Ok(())
}
