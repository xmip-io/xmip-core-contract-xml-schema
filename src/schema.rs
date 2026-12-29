//! An XML Schema, compiled once when it is bound, and a document held to
//! it: XML Schema 1.1 whole, structures and data types, by the
//! estate's XML engine, which reads 1.0's schemas too.
//!
//! What a schema includes, imports, redefines or overrides is read from the
//! files its `schemaLocation`s name, relative to the schema's own, as the
//! schemas of a standard refer to each other across folders. Nothing is ever
//! read over a network (ADR-0045): an address is passed over, as the
//! standard lets a location be, and what is then missing refuses the schema
//! by name when it is bound. A document's own `xsi:schemaLocation` is not
//! followed: which schema a Party's document is held to is the Location's
//! to say.

use std::path::Path;

use codec::xml::model;
use codec::xml::tree::Refused;
use contract::{ContractError, ValidationIssue};
use xml_engine::{ParseOptions, ValidationOptions};

/// The most departures named of one document.
const NAMED: usize = 100;

/// A bound XML Schema, compiled.
#[derive(Debug)]
pub struct Schema {
    compiled: xml_engine::Schema,
    target_namespace: Option<String>,
}

impl Schema {
    /// The schema document `text`, read from the file `place` where it has
    /// one: without, it can name no other.
    ///
    /// # Errors
    /// It is not well-formed or no schema, or a component it refers to is
    /// nowhere; the refusal says which.
    pub fn parse(text: &str, place: Option<&Path>) -> Result<Self, ContractError> {
        let document = model::own(text, place).map_err(refused)?;
        let mut builder = xml_engine::Schema::builder().schema(&document);
        if place.is_some() {
            builder = builder.allow_file_access_with(ParseOptions::default().line_numbers(true));
        }
        let compiled = builder.build().map_err(refused)?;
        let target_namespace = document
            .root()
            .children()
            .find_map(|child| child.attribute(None, "targetNamespace"))
            .map(|named| named.string_value());
        Ok(Self {
            compiled,
            target_namespace,
        })
    }

    #[must_use]
    pub fn target_namespace(&self) -> Option<&str> {
        self.target_namespace.as_deref()
    }

    /// Every departure of the document `text` from this schema, a hundred at
    /// most: coded by the rule of the standard it breaks,
    /// `cvc-complex-type.2.4` say, at the path of the element. The inner
    /// error where the text is not a document.
    ///
    /// # Errors
    /// The document could not be judged: it takes more work than a document
    /// of its length has a claim to.
    pub fn check(
        &self,
        text: &str,
    ) -> Result<Result<Vec<ValidationIssue>, Refused>, ContractError> {
        let document = match model::sent(text) {
            Ok(document) => document,
            Err(refused) => return Ok(Err(refused)),
        };
        let options = ValidationOptions::default()
            .max_violations(NAMED)
            .max_steps(model::steps(text, 1_000));
        let judged = self
            .compiled
            .assess(&document, &options)
            .map_err(unjudged)?;
        Ok(Ok(judged
            .violations()
            .iter()
            .map(|departure| {
                ValidationIssue::at(
                    departure.rule,
                    departure.message.clone(),
                    departure.path.clone(),
                )
            })
            .collect()))
    }
}

fn refused(reason: impl std::fmt::Display) -> ContractError {
    ContractError::new(format!("schema refused: {reason}"))
}

fn unjudged(failed: impl std::fmt::Display) -> ContractError {
    ContractError::new(format!("the document could not be judged: {failed}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A schema whose `r` holds `content`.
    fn holding(content: &str, beside: &str) -> Schema {
        let text = format!(
            "<xs:schema xmlns:xs='http://www.w3.org/2001/XMLSchema'>\
             <xs:element name='r'><xs:complexType>{content}</xs:complexType></xs:element>\
             {beside}</xs:schema>"
        );
        Schema::parse(&text, None).expect("the schema should bind")
    }

    fn departures(schema: &Schema, document: &str) -> Vec<(String, String)> {
        schema
            .check(document)
            .expect("the document should be judged")
            .expect("the document should be well-formed")
            .into_iter()
            .map(|issue| (issue.code.to_string(), issue.path.unwrap_or_default()))
            .collect()
    }

    #[test]
    fn what_was_refused_until_2026_12_29_is_held() {
        let group = holding(
            "<xs:group ref='g' maxOccurs='2'/>",
            "<xs:group name='g'><xs:choice><xs:element name='a' type='code'/>\
             <xs:element name='b'><xs:simpleType><xs:union memberTypes='xs:int code'/>\
             </xs:simpleType></xs:element></xs:choice></xs:group>\
             <xs:simpleType name='code'><xs:restriction base='xs:string'>\
             <xs:pattern value='[A-Z]{2}\\d'/></xs:restriction></xs:simpleType>",
        );
        assert_eq!(departures(&group, "<r><a>AB1</a><b>7</b></r>"), []);
        let wrong = departures(&group, "<r><a>AB</a><b>x</b></r>");
        assert_eq!(wrong.len(), 2, "{wrong:?}");
        assert_eq!(wrong[0].1, "/r/a");
        let keyed = holding(
            "<xs:sequence><xs:element name='i' maxOccurs='9'><xs:complexType>\
             <xs:attribute name='k'/></xs:complexType></xs:element></xs:sequence>\
             <xs:assert test='count(i) mod 2 = 0'/>",
            "",
        );
        assert_eq!(departures(&keyed, "<r><i k='1'/><i k='2'/></r>"), []);
        assert_eq!(
            departures(&keyed, "<r><i k='1'/></r>")[0].0,
            "cvc-assertion",
            "an assertion of 1.1"
        );
    }

    #[test]
    fn a_date_and_a_number_are_held_to_their_types() {
        let one = |builtin: &str, value: &str| {
            let schema = format!(
                "<xs:schema xmlns:xs='http://www.w3.org/2001/XMLSchema'>\
                 <xs:element name='v' type='xs:{builtin}'/></xs:schema>"
            );
            let schema = Schema::parse(&schema, None).expect("the schema should bind");
            departures(&schema, &format!("<v>{value}</v>")).is_empty()
        };
        for (builtin, value) in [
            ("date", "2024-02-29"),
            ("dateTime", "2026-12-29T24:00:00Z"),
            ("byte", "-128"),
            ("unsignedLong", "18446744073709551615"),
            ("integer", "99999999999999999999999"),
            ("decimal", "+.5"),
            ("duration", "P1Y2M3DT4H"),
        ] {
            assert!(one(builtin, value), "{builtin} {value}");
        }
        for (builtin, value) in [
            ("date", "2026-02-31"),
            ("dateTime", "2026-12-29"),
            ("byte", "128"),
            ("unsignedLong", "18446744073709551616"),
            ("positiveInteger", "0"),
            ("decimal", "1e3"),
            ("boolean", "yes"),
        ] {
            assert!(!one(builtin, value), "{builtin} {value}");
        }
    }

    #[test]
    fn a_schema_reads_those_it_names_beside_it_and_never_an_address() {
        let folder = file::temporary::Folder::new("xml-schema-include");
        std::fs::create_dir_all(folder.join("common")).expect("the folder should be made");
        std::fs::create_dir_all(folder.join("main")).expect("the folder should be made");
        let schema = |body: &str| {
            format!("<xs:schema xmlns:xs='http://www.w3.org/2001/XMLSchema'>{body}</xs:schema>")
        };
        let common = schema(
            "<xs:simpleType name='two'><xs:restriction base='xs:int'>\
                             <xs:maxInclusive value='2'/></xs:restriction></xs:simpleType>",
        );
        std::fs::write(folder.join("common/types.xsd"), common).expect("it should be written");
        let named = |location: &str| {
            schema(&format!(
                "<xs:include schemaLocation='{location}'/><xs:element name='n' type='two'/>"
            ))
        };
        let place = folder.join("main/n.xsd");
        let bound = Schema::parse(&named("../common/types.xsd"), Some(&place))
            .expect("the schema beside it should be read");
        assert_eq!(departures(&bound, "<n>2</n>"), []);
        assert_eq!(departures(&bound, "<n>3</n>").len(), 1);
        for location in ["http://example.org/types.xsd", "missing.xsd"] {
            let refused = Schema::parse(&named(location), Some(&place))
                .expect_err("the type it needs is nowhere");
            assert!(refused.message.contains("two"), "{}", refused.message);
        }
        let alone = Schema::parse(&named("../common/types.xsd"), None);
        assert!(alone.is_err(), "text with no place names no file");
    }

    #[test]
    fn a_document_that_is_not_a_schema_is_refused() {
        for text in ["<order/>", "<broken", ""] {
            let refused = Schema::parse(text, None).expect_err("it is no schema");
            assert!(
                refused.message.starts_with("schema refused: "),
                "{}",
                refused.message
            );
        }
    }

    #[test]
    fn a_document_does_not_choose_what_it_is_held_to() {
        let schema = holding("<xs:sequence/>", "");
        let own = "<r xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' \
                   xsi:noNamespaceSchemaLocation='file:///etc/other.xsd'><x/></r>";
        assert_eq!(departures(&schema, own).len(), 1);
    }
}
