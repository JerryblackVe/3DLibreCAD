// SPDX-License-Identifier: MPL-2.0
//! Initial in-memory document registry. Not a persistent CAD document format.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

pub mod tools;

/// Session-local identifier. Not yet a persistent identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DocumentId(u64);

impl DocumentId {
    /// Identifier in the current session only.
    pub fn from_session_value(value: u64) -> Self {
        Self(value)
    }

    pub fn session_value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DocumentError {
    EmptyName,
    NameTooLong,
    IdExhausted,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Document {
    id: DocumentId,
    name: String,
}

impl Document {
    pub fn id(&self) -> DocumentId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Owns the documents of one application session.
#[derive(Debug, Default)]
pub struct Documents {
    next_id: u64,
    documents: BTreeMap<DocumentId, Document>,
}

impl Documents {
    /// Creates an independent document. Invalid input leaves state unchanged.
    pub fn create(&mut self, name: &str) -> Result<DocumentId, DocumentError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DocumentError::EmptyName);
        }
        if name.len() > 256 {
            return Err(DocumentError::NameTooLong);
        }

        let next = self
            .next_id
            .checked_add(1)
            .ok_or(DocumentError::IdExhausted)?;
        let id = DocumentId(next);
        self.documents.insert(
            id,
            Document {
                id,
                name: name.to_owned(),
            },
        );
        self.next_id = next;
        Ok(id)
    }

    pub fn get(&self, id: DocumentId) -> Option<&Document> {
        self.documents.get(&id)
    }

    pub fn len(&self) -> usize {
        self.documents.len()
    }

    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_documents_have_distinct_ids() {
        let mut documents = Documents::default();
        let a = documents.create("A").unwrap();
        let b = documents.create("B").unwrap();

        assert_ne!(a, b);
        assert_eq!(documents.get(a).unwrap().id(), a);
        assert_eq!(documents.get(a).unwrap().name(), "A");
        assert_eq!(documents.get(b).unwrap().name(), "B");
        assert_eq!(documents.len(), 2);
    }

    #[test]
    fn invalid_names_do_not_change_registry() {
        let mut documents = Documents::default();
        assert_eq!(documents.create("  "), Err(DocumentError::EmptyName));
        assert_eq!(
            documents.create(&"x".repeat(257)),
            Err(DocumentError::NameTooLong)
        );
        assert!(documents.is_empty());
        assert_eq!(documents.create(" A ").unwrap(), DocumentId(1));
    }

    #[test]
    fn unknown_document_is_not_created() {
        let documents = Documents::default();
        assert!(documents.get(DocumentId(999)).is_none());
        assert!(documents.is_empty());
    }

    #[test]
    fn id_exhaustion_preserves_state() {
        let mut documents = Documents {
            next_id: u64::MAX,
            ..Documents::default()
        };
        assert_eq!(documents.create("A"), Err(DocumentError::IdExhausted));
        assert!(documents.is_empty());
    }
}
