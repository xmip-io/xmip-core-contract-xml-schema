#![forbid(unsafe_code)]

//! The XML content contract — a technology of `xmip-core-contract`.
//!
//! Two claims, decided 2026-09-07: **well-formedness is a given** and is always
//! checked, and **conformance is a given once a contract is named** — a Receive
//! or Send Location that refers to this contract with a schema bound has every
//! Stream validated against that schema. An unbound contract is the first claim
//! alone.
//!
//! The schema language is XML Schema 1.1 whole, and 1.0 ([`schema`]). A schema
//! that is none, or that refers to what is nowhere, is refused when it is
//! bound, so an operator learns at configuration time, not from a Stream that
//! passed.
//!
//! **Built with its `declaration` feature alone** the crate is
//! [`declaration`].

#[cfg(feature = "declaration")]
pub mod declaration;

#[cfg(feature = "default")]
pub mod schema;

#[cfg(feature = "default")]
use codec::xml::model;
#[cfg(feature = "default")]
use codec::xml::tree::Refused;
#[cfg(feature = "default")]
use contract::{
    Contract, ContractDescriptor, ContractError, ContractFactory, ContractId, ValidationIssue,
    ValidationResult,
};
#[cfg(feature = "default")]
use schema::Schema;
#[cfg(feature = "default")]
use stream::BaseStream;
#[cfg(feature = "default")]
use xcore::settings::Settings;

/// The XML contract, bare or bound to a schema.
#[cfg(feature = "default")]
#[derive(Debug)]
pub struct XmlSchema {
    descriptor: ContractDescriptor,
    schema: Option<Schema>,
}

#[cfg(feature = "default")]
impl XmlSchema {
    /// Well-formedness only.
    #[must_use]
    pub fn new() -> Self {
        Self {
            descriptor: descriptor("xml-schema".to_string()),
            schema: None,
        }
    }

    /// Well-formedness and conformance to the XML Schema document `text`,
    /// which stands alone: it names no other schema.
    ///
    /// # Errors
    /// The document is no schema that binds ([`Schema::parse`]).
    pub fn with_schema(text: &str) -> Result<Self, ContractError> {
        Schema::parse(text, None).map(Self::bound)
    }

    fn bound(schema: Schema) -> Self {
        let name = schema.target_namespace().unwrap_or("bound");
        Self {
            descriptor: descriptor(format!("xml-schema:{name}")),
            schema: Some(schema),
        }
    }

    /// Whether a schema is bound.
    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.schema.is_some()
    }
}

#[cfg(feature = "default")]
impl Default for XmlSchema {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "default")]
fn descriptor(id: String) -> ContractDescriptor {
    ContractDescriptor {
        id: ContractId(id),
        version: "1".to_string(),
        representation: codec::mime::XML.to_string(),
    }
}

#[cfg(feature = "default")]
impl Contract for XmlSchema {
    fn descriptor(&self) -> &ContractDescriptor {
        &self.descriptor
    }

    fn identify(&self, stream: &BaseStream) -> Result<bool, ContractError> {
        contract::media::holds_xml(stream)
    }

    /// Bare, the Stream is held well-formed a piece at a time and nothing
    /// of it is kept (`codec::xml::well_formed`), so it holds in bounded
    /// memory however large the Stream (open problem 50, 2026-12-02); bound,
    /// the document is read whole into the model the schema is held over,
    /// once with the paths and the stylesheets that read it
    /// (`BaseStream::form`).
    fn validate(&self, stream: &BaseStream) -> Result<ValidationResult, ContractError> {
        let Some(schema) = &self.schema else {
            return well_formed(stream);
        };
        let text = match contract::text(stream)? {
            Ok(text) => text,
            Err(error) => return Ok(malformed(format!("not UTF-8 text: {error}"), None)),
        };
        Ok(match stream.form(|_| model::sent(text)) {
            Ok(document) => ValidationResult::of(schema.check(&document, text)?),
            Err(refused) => {
                let (line, column) = codec::place::line_and_column(text, refused.at);
                not_well_formed(&refused, line, column)
            }
        })
    }
}

/// The bytes a bare validation reads a Stream in.
#[cfg(feature = "default")]
const PIECE: usize = 64 * 1024;

/// `stream` held well-formed a piece at a time and never whole; where it is
/// not, its one issue, placed by reading it again up to where it stopped.
#[cfg(feature = "default")]
fn well_formed(stream: &BaseStream) -> Result<ValidationResult, ContractError> {
    let unread = contract::unread;
    let reading = std::io::BufReader::with_capacity(PIECE, stream.reader().map_err(unread)?);
    let Err(refused) = codec::xml::well_formed(reading).map_err(unread)? else {
        return Ok(ValidationResult::of(Vec::new()));
    };
    let again = stream.reader().map_err(unread)?;
    let (line, column) = codec::place::line_and_column_read(again, refused.at).map_err(unread)?;
    Ok(not_well_formed(&refused, line, column))
}

/// The issue of a document that is not well-formed, at `line` and `column`.
#[cfg(feature = "default")]
fn not_well_formed(refused: &Refused, line: usize, column: usize) -> ValidationResult {
    malformed(
        format!("not well-formed XML: {refused}"),
        Some(format!("line {line} column {column}")),
    )
}

#[cfg(feature = "default")]
fn malformed(message: String, path: Option<String>) -> ValidationResult {
    ValidationResult::of(vec![ValidationIssue::new("malformed", message, path)])
}

/// Loads the contract a Location names: an empty reference is the bare
/// contract, anything else is the path of a schema file.
#[cfg(feature = "default")]
#[derive(Debug)]
pub struct XmlSchemaFactory;

#[cfg(feature = "default")]
impl ContractFactory for XmlSchemaFactory {
    fn technology(&self) -> &'static str {
        declaration::NAME
    }

    fn settings(&self) -> &'static Settings {
        declaration::SETTINGS
    }

    fn load(&self, reference: &str) -> Result<Box<dyn Contract>, ContractError> {
        if reference.trim().is_empty() {
            return Ok(Box::new(XmlSchema::new()));
        }
        let place = std::path::Path::new(reference);
        let text = codec::xml::file(place).map_err(|error| ContractError {
            message: format!("cannot read schema {reference}: {error}"),
        })?;
        let schema = Schema::parse(&text, Some(place))?;
        Ok(Box::new(XmlSchema::bound(schema)))
    }
}

// Declared here and not in `tests`: a path from an inline module passes
// through a directory named for it that does not exist, which Windows
// forgives and Linux does not.
#[cfg(feature = "default")]
#[cfg(test)]
#[path = "../tests/measured/order.rs"]
mod order;

#[cfg(test)]
mod tests {
    use super::*;
    use contract::fixture::stream_as as stream;

    use crate::order::ORDER;

    #[test]
    fn bare_contract_holds_well_formed_xml_only() {
        let bare = XmlSchema::new();
        let held = bare
            .validate(&stream("<a><b/>text</a>", None))
            .expect("a Stream in memory should be judged");
        assert!(held.valid);
        let broken = bare
            .validate(&stream("<a><b></a>", None))
            .expect("a Stream in memory should be judged");
        assert_eq!(broken.issues[0].code, "malformed");
        assert!(
            broken.issues[0]
                .path
                .as_deref()
                .is_some_and(|p| p.starts_with("line 1"))
        );
    }

    #[test]
    fn bare_contract_refuses_what_the_tree_refuses_placed_by_its_line_and_column() {
        let bare = XmlSchema::new();
        let held = bare
            .validate(&stream("<a>\n  <p:b/>\n</a>", None))
            .expect("a Stream in memory should be judged");
        let issue = &held.issues[0];
        assert_eq!(issue.code, "malformed");
        assert!(
            issue
                .message
                .contains("the prefix 'p' is bound to no namespace at byte 6"),
            "{}",
            issue.message
        );
        assert_eq!(issue.path.as_deref(), Some("line 2 column 3"));
        let declared = "<a xmlns:p='urn:p'>\n  <p:b/>\n</a>";
        assert!(
            bare.validate(&stream(declared, None))
                .expect("a Stream in memory should be judged")
                .valid
        );
    }

    #[test]
    fn bound_contract_holds_a_conforming_order() {
        let bound = XmlSchema::with_schema(ORDER).expect("the order schema should bind");
        assert_eq!(bound.descriptor().id.0, "xml-schema:urn:example:order");
        let text = r#"<order xmlns="urn:example:order" currency="SEK">
  <id>A1</id><line><sku>X</sku><qty>2</qty></line><line><sku>Y</sku><qty>1</qty></line>
</order>"#;
        let held = bound
            .validate(&stream(text, None))
            .expect("a Stream in memory should be judged");
        assert!(held.valid, "issues: {:?}", held.issues);
    }

    #[test]
    fn bound_contract_names_every_departure_with_its_path() {
        let bound = XmlSchema::with_schema(ORDER).expect("the order schema should bind");
        let text = r#"<order xmlns="urn:example:order"><id>A1</id><line><sku>X</sku><qty>0</qty></line><extra/></order>"#;
        let held = bound
            .validate(&stream(text, None))
            .expect("a Stream in memory should be judged");
        assert!(!held.valid);
        let seen: Vec<(String, String)> = held
            .issues
            .iter()
            .map(|i| (i.code.to_string(), i.path.clone().unwrap_or_default()))
            .collect();
        let has = |code: &str, path: &str| seen.iter().any(|(c, p)| c == code && p == path);
        assert!(has("cvc-complex-type.4", "/order"), "{seen:?}");
        assert!(has("cvc-datatype-valid", "/order/line/qty"), "{seen:?}");
        assert!(has("cvc-complex-type.2.4", "/order/extra"), "{seen:?}");
        let elsewhere = bound
            .validate(&stream("<order currency='SEK'/>", None))
            .expect("a Stream in memory should be judged");
        assert!(!elsewhere.valid, "an order of no namespace is another's");
    }

    #[test]
    fn identifies_by_media_type_or_first_byte() {
        let bare = XmlSchema::new();
        assert!(
            bare.identify(&stream("x", Some(codec::mime::TEXT_XML)))
                .expect("a Stream in memory should be looked at")
        );
        assert!(
            bare.identify(&stream("x", Some("application/soap+xml; charset=utf-8")))
                .expect("a Stream in memory should be looked at")
        );
        assert!(
            bare.identify(&stream("  <a/>", None))
                .expect("a Stream in memory should be looked at")
        );
        assert!(
            !bare
                .identify(&stream("a,b", Some(codec::mime::CSV)))
                .expect("a Stream in memory should be looked at")
        );
    }

    #[test]
    fn the_factory_loads_bare_and_bound() {
        let factory = XmlSchemaFactory;
        assert_eq!(factory.technology(), "xml-schema");
        let bare = factory
            .load("")
            .expect("an empty reference should load the bare contract");
        assert_eq!(bare.descriptor().id.0, "xml-schema");
        let dir = file::temporary::Folder::new("xml-schema");
        let file = dir.join("order.xsd");
        std::fs::write(&file, ORDER).expect("the schema should be written to the test's folder");
        let bound = factory
            .load(file.to_str().expect("the test's folder should be UTF-8"))
            .expect("the schema file should bind");
        assert_eq!(bound.descriptor().id.0, "xml-schema:urn:example:order");
        let wide = format!(
            "\u{feff}{}",
            ORDER.replacen("?>", " encoding=\"UTF-16\"?>", 1)
        );
        std::fs::write(&file, codec::utf16::encode(&wide)).expect("it should be written");
        let bound = factory
            .load(file.to_str().expect("the test's folder should be UTF-8"))
            .expect("a schema in UTF-16 should bind");
        assert_eq!(bound.descriptor().id.0, "xml-schema:urn:example:order");
        let wrong = dir.join("wrong.xsd");
        std::fs::write(&wrong, b"<a>\xff</a>").expect("it should be written");
        assert!(
            factory.load(wrong.to_str().expect("UTF-8")).is_err(),
            "not its encoding"
        );
        let missing = dir.join("missing.xsd");
        assert!(
            factory
                .load(missing.to_str().expect("the test's folder should be UTF-8"))
                .is_err()
        );
    }

    #[test]
    fn xml_schema_declares_its_settings_and_reads_through_them() {
        use declaration::SETTINGS;
        use xcore::settings::{Applies, given};
        SETTINGS.assert_sound();
        assert!(XmlSchemaFactory.open(Applies::Both, &[]).is_ok(), "bare");
        let unread = XmlSchemaFactory
            .open(
                Applies::Receive,
                &[given("reference", "/no/such/order.xsd")],
            )
            .err()
            .expect("a file that cannot be read should be refused");
        assert!(
            unread.message.contains("/no/such/order.xsd"),
            "{}",
            unread.message
        );
        let refused = XmlSchemaFactory
            .open(Applies::Send, &[given("unheard_of", "x")])
            .err()
            .expect("an unknown setting should be refused");
        assert!(
            refused.message.contains("unheard_of"),
            "{}",
            refused.message
        );
    }
}
