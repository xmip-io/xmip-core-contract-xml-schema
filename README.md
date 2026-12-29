# xmip-core-contract-xml-schema

The XML (Extensible Markup Language) content contract, a technology of
[xmip-core-contract](https://github.com/xmip-io/xmip-core-contract).

Two claims. **Well-formedness is a given**: every Stream this contract sees is
read by the estate's one XML reader, and a Stream that is not XML fails with
the line and column. Bare, with no schema bound, the Stream is held
well-formed a piece at a time as it is read, never whole
(`codec::xml::well_formed`, refusing what the tree refuses in the same
words), so it holds in bounded memory whatever its size; bound, the document
passes the same reader and is then read whole into the model the schema is
held over (open problem 50).
**Conformance once a schema is bound**: every Stream is validated against
that schema, and each departure is reported with the XPath of where it
happened, coded by the rule of the standard it breaks,
`cvc-complex-type.2.4` say; a hundred of one document at most.

The language is XML Schema 1.1 whole, and 1.0, by the estate's XML engine
(ADR-0042, amendment 2026-12-29). A schema that is none, or that refers to a
component that is nowhere, is refused when bound, by name, so the operator
learns at configuration time. What a schema includes, imports, redefines or
overrides is read from the files its `schemaLocation`s name, relative to its
own, and never over a network (ADR-0045); a document's own
`xsi:schemaLocation` is not followed, because which schema a Party's document
is held to is the Location's to say.

## The declaration

`src/declaration.rs`: `SETTINGS`, `reference`, the path of the XML Schema
documents are held to, and `NAME`, `xml-schema`, the word a Validate step's
`format` names it by ([Adding a
contract](../doc/adding-a-contract.md#the-declaration)).

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
