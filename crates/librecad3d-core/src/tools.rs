// SPDX-License-Identifier: MPL-2.0
//! Internal, typed tool registry. Not yet the serialized SDK contract.

use crate::{DocumentError, DocumentId, Documents};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    ReadDocuments,
    CreateDocument,
}

/// Trusted host supplies grants; never deserialize these from tool arguments.
#[derive(Debug, Default, Clone, Copy)]
pub struct Grants {
    pub read_documents: bool,
    pub create_document: bool,
}

impl Grants {
    fn allows(self, permission: Permission) -> bool {
        match permission {
            Permission::ReadDocuments => self.read_documents,
            Permission::CreateDocument => self.create_document,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    DocumentName,
    SessionDocumentId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputKind {
    CreatedDocumentId,
    DocumentInfo,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Input<'a> {
    CreateDocument { name: &'a str },
    GetDocument { id: DocumentId },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Output {
    DocumentCreated { id: DocumentId },
    DocumentInfo { id: DocumentId, name: String },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ToolError {
    UnknownTool,
    PermissionDenied,
    InvalidInput,
    DocumentNotFound,
    Document(DocumentError),
}

impl ToolError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownTool => "unknown_tool",
            Self::PermissionDenied => "permission_denied",
            Self::InvalidInput => "invalid_input",
            Self::DocumentNotFound => "document_not_found",
            Self::Document(DocumentError::EmptyName) => "empty_name",
            Self::Document(DocumentError::NameTooLong) => "name_too_long",
            Self::Document(DocumentError::IdExhausted) => "id_exhausted",
        }
    }
}

#[derive(Debug)]
pub struct ToolDescriptor {
    pub id: &'static str,
    pub version: u32,
    pub description_es: &'static str,
    pub category: &'static str,
    pub permission: Permission,
    pub mutates: bool,
    pub input: InputKind,
    pub output: OutputKind,
}

type Handler = fn(&mut Documents, Input<'_>) -> Result<Output, ToolError>;

struct Entry {
    descriptor: ToolDescriptor,
    handler: Handler,
}

const CREATE: &str = "core.documents.create";
const GET: &str = "core.documents.get";

static ENTRIES: [Entry; 2] = [
    Entry {
        descriptor: ToolDescriptor {
            id: CREATE,
            version: 1,
            description_es: "Crear un documento independiente en la sesión.",
            category: "documents",
            permission: Permission::CreateDocument,
            mutates: true,
            input: InputKind::DocumentName,
            output: OutputKind::CreatedDocumentId,
        },
        handler: create,
    },
    Entry {
        descriptor: ToolDescriptor {
            id: GET,
            version: 1,
            description_es: "Consultar un documento por su identificador de sesión.",
            category: "documents",
            permission: Permission::ReadDocuments,
            mutates: false,
            input: InputKind::SessionDocumentId,
            output: OutputKind::DocumentInfo,
        },
        handler: get,
    },
];

pub fn catalog() -> impl ExactSizeIterator<Item = &'static ToolDescriptor> {
    ENTRIES.iter().map(|entry| &entry.descriptor)
}

fn create(documents: &mut Documents, input: Input<'_>) -> Result<Output, ToolError> {
    let Input::CreateDocument { name } = input else {
        return Err(ToolError::InvalidInput);
    };
    let id = documents.create(name).map_err(ToolError::Document)?;
    Ok(Output::DocumentCreated { id })
}

fn get(documents: &mut Documents, input: Input<'_>) -> Result<Output, ToolError> {
    let Input::GetDocument { id } = input else {
        return Err(ToolError::InvalidInput);
    };
    let document = documents.get(id).ok_or(ToolError::DocumentNotFound)?;
    Ok(Output::DocumentInfo {
        id: document.id(),
        name: document.name().to_owned(),
    })
}

/// One session owns its documents. Exclusive access serializes execution.
/// Grants are host-wide in this prototype, not yet per-document authorization.
#[derive(Debug, Default)]
pub struct Dispatcher {
    documents: Documents,
}

impl Dispatcher {
    pub fn call(
        &mut self,
        id: &str,
        input: Input<'_>,
        grants: Grants,
    ) -> Result<Output, ToolError> {
        let entry = ENTRIES
            .iter()
            .find(|entry| entry.descriptor.id == id)
            .ok_or(ToolError::UnknownTool)?;
        if !grants.allows(entry.descriptor.permission) {
            return Err(ToolError::PermissionDenied);
        }
        (entry.handler)(&mut self.documents, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Grants = Grants {
        read_documents: true,
        create_document: true,
    };

    fn add(dispatcher: &mut Dispatcher, name: &str) -> DocumentId {
        match dispatcher
            .call(CREATE, Input::CreateDocument { name }, ALL)
            .unwrap()
        {
            Output::DocumentCreated { id } => id,
            _ => panic!("wrong output"),
        }
    }

    #[test]
    fn catalog_ids_are_unique_and_callable() {
        let mut dispatcher = Dispatcher::default();
        let id = add(&mut dispatcher, "A");
        let mut ids = std::collections::BTreeSet::new();
        for tool in catalog() {
            assert!(ids.insert(tool.id));
            assert_eq!(tool.version, 1);
            let input = match tool.input {
                InputKind::DocumentName => Input::CreateDocument { name: "B" },
                InputKind::SessionDocumentId => Input::GetDocument { id },
            };
            let output = dispatcher.call(tool.id, input, ALL).unwrap();
            assert!(matches!(
                (tool.output, output),
                (OutputKind::CreatedDocumentId, Output::DocumentCreated { .. })
                    | (OutputKind::DocumentInfo, Output::DocumentInfo { .. })
            ));
        }
        assert_eq!(ids.len(), 2);
    }

    #[test]
    fn explicit_document_context_is_independent() {
        let mut dispatcher = Dispatcher::default();
        let a = add(&mut dispatcher, "A");
        let b = add(&mut dispatcher, "B");
        assert_ne!(a, b);
        for (id, name) in [(a, "A"), (b, "B")] {
            assert_eq!(
                dispatcher.call(GET, Input::GetDocument { id }, ALL),
                Ok(Output::DocumentInfo {
                    id,
                    name: name.to_owned(),
                })
            );
        }
    }

    #[test]
    fn default_denies_and_does_not_allocate() {
        let mut dispatcher = Dispatcher::default();
        assert_eq!(
            dispatcher.call(
                CREATE,
                Input::CreateDocument { name: "X" },
                Grants::default()
            ),
            Err(ToolError::PermissionDenied)
        );
        assert_eq!(add(&mut dispatcher, "A").session_value(), 1);
    }

    #[test]
    fn permissions_are_separate() {
        let mut dispatcher = Dispatcher::default();
        let id = add(&mut dispatcher, "A");
        let read = Grants {
            read_documents: true,
            ..Grants::default()
        };
        let write = Grants {
            create_document: true,
            ..Grants::default()
        };
        assert!(dispatcher.call(GET, Input::GetDocument { id }, read).is_ok());
        assert_eq!(
            dispatcher.call(GET, Input::GetDocument { id }, write),
            Err(ToolError::PermissionDenied)
        );
        assert_eq!(
            dispatcher.call(CREATE, Input::CreateDocument { name: "B" }, read),
            Err(ToolError::PermissionDenied)
        );
    }

    #[test]
    fn invalid_requests_leave_state_unchanged() {
        let mut dispatcher = Dispatcher::default();
        let id = DocumentId::from_session_value(99);
        assert_eq!(
            dispatcher.call(CREATE, Input::GetDocument { id }, ALL),
            Err(ToolError::InvalidInput)
        );
        assert_eq!(
            dispatcher.call(CREATE, Input::CreateDocument { name: " " }, ALL),
            Err(ToolError::Document(DocumentError::EmptyName))
        );
        assert_eq!(
            dispatcher.call("missing", Input::GetDocument { id }, ALL),
            Err(ToolError::UnknownTool)
        );
        assert_eq!(
            dispatcher.call(GET, Input::GetDocument { id }, ALL),
            Err(ToolError::DocumentNotFound)
        );
        assert_eq!(add(&mut dispatcher, "A").session_value(), 1);
    }
}
