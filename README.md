# xmip-core-contract-xml-schema

The XML (Extensible Markup Language) content contract, a technology of
[xmip-core-contract](https://github.com/xmip-io/xmip-core-contract).

Two claims. **Well-formedness is a given**: every Stream this contract sees is
read by the estate's one XML reader, and a Stream that is not XML fails with
the line and column. Bare, with no schema bound, the Stream is held
well-formed a piece at a time as it is read, never whole
(`codec::xml::well_formed`, refusing what the tree refuses in the same
words), so it holds in bounded memory whatever its size; bound, the document
is read whole into the tree (`codec::xml::tree`), which the schema's checks
walk (open problem 50).
**Conformance once a schema is bound**: every Stream is validated against
that schema, and each departure is reported with the XPath of where it
happened and what refused it.

`src/schema.rs` lists the XML Schema subset supported. A schema outside it is
refused when bound, by name, so the operator learns at configuration time. The
XPath of a departure is spelled only when one is raised, and `xs:date`,
`xs:time` and `xs:dateTime` are read by the estate's one calendar,
`codec::civil`, each field in its range. A whole number is held to its type's
range: `xs:byte` to 8 bits, `xs:short` to 16, `xs:int` to 32, `xs:long` to
64, the unsigned ones alike, and `xs:integer` and those named by their sign
to no size.

## The declaration

`src/declaration.rs`: `SETTINGS`, `reference`, the path of the XML Schema
documents are held to, and `NAME`, `xml-schema`, the word a Validate step's
`format` names it by ([Adding a
contract](../doc/adding-a-contract.md#the-declaration)).

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
