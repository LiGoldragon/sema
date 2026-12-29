#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Heading_Data {
    pub depth: super::document::Depth,
    pub title: super::document::Title,
    pub line: super::markdown::Line,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Piece {
    Heading(Heading_Data),
    Block(super::document::Block),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Pieces(pub alloc::vec::Vec<Piece>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OpenSection {
    pub depth: super::document::Depth,
    pub title: super::document::Title,
    pub block_vector: alloc::vec::Vec<super::document::Block>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SourceLines(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Close(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FrontLines {
    pub source_lines: SourceLines,
    pub close: Close,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Index(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MissingField {
    pub index: Index,
    pub front_matter_field: super::markdown::FrontMatterField,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PlacedBlock {
    pub place: super::document::Place,
    pub block: super::document::Block,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Remaining(pub alloc::vec::Vec<super::document::Text>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PendingEdit {
    pub edit: super::document::Edit,
    pub remaining: Remaining,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Parent(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PrintTask {
    pub parent: Parent,
    pub print_step: PrintStep,
    pub depth: super::document::Depth,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Header(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Row_Data {
    pub text_vector: alloc::vec::Vec<super::document::Text>,
    pub header: Header,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum PrintStep {
    Block(super::document::Block),
    Text(super::document::Text),
    Row(Row_Data),
}
#[rustfmt::skip]
pub trait Readable {
    fn pieces(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<Piece>, super::markdown::Line>;
    fn piece(&self) -> core::result::Result<Piece, super::markdown::Line>;
    fn contained(
        &self,
    ) -> core::result::Result<
        alloc::vec::Vec<super::document::Block>,
        super::markdown::Line,
    >;
    fn list(
        &self,
    ) -> core::result::Result<super::document::Block, super::markdown::Line>;
    fn table(
        &self,
    ) -> core::result::Result<super::document::Block, super::markdown::Line>;
    fn text(&self) -> core::result::Result<super::document::Text, super::markdown::Line>;
    fn text_part(
        &self,
    ) -> core::result::Result<super::document::TextPart, super::markdown::Line>;
    fn line(&self) -> super::markdown::Line;
}
#[rustfmt::skip]
pub trait Nestable {
    fn nested(
        &self,
    ) -> core::result::Result<
        alloc::vec::Vec<super::document::Block>,
        super::markdown::Line,
    >;
}
#[rustfmt::skip]
pub trait Quotable {
    fn quote(&self, input: i64) -> super::markdown::ReadRefusal;
}
#[rustfmt::skip]
pub trait Configurable {
    fn sema() -> Self
    where
        Self: Sized;
}
#[rustfmt::skip]
pub trait FrontMatterReadable {
    fn front_matter(
        &self,
    ) -> core::result::Result<super::module::FrontMatter, super::markdown::ReadRefusal>;
    fn refused(&self, input: i64) -> super::markdown::ReadRefusal;
    fn missing(&self, input: MissingField) -> super::markdown::ReadRefusal;
}
#[rustfmt::skip]
pub trait ScalarReadable {
    fn plain_scalar(&self) -> bool;
    fn description(&self) -> core::option::Option<alloc::string::String>;
    fn printed_description(&self) -> alloc::string::String;
    fn names(&self) -> core::option::Option<alloc::vec::Vec<super::module::ModuleName>>;
    fn name(&self) -> core::option::Option<super::module::ModuleName>;
}
#[rustfmt::skip]
pub trait Spellable {
    fn spelling(&self) -> alloc::string::String;
    fn spelled(input: alloc::string::String) -> core::option::Option<Self>
    where
        Self: Sized;
}
#[rustfmt::skip]
pub trait Bulleted {
    fn bullet() -> Self
    where
        Self: Sized;
}
#[rustfmt::skip]
pub trait Placeable {
    fn placed(&self) -> alloc::vec::Vec<PlacedBlock>;
}
#[rustfmt::skip]
pub trait Relatable {
    fn under(&self, input: alloc::vec::Vec<super::document::Text>) -> bool;
    fn within(
        &self,
        input: alloc::vec::Vec<super::document::Text>,
    ) -> super::document::Place;
}
#[rustfmt::skip]
pub trait Textual {
    fn own_texts(&self) -> alloc::vec::Vec<super::document::Text>;
}
#[rustfmt::skip]
pub trait Searchable {
    fn plain(&self) -> alloc::string::String;
    fn references(&self) -> alloc::vec::Vec<super::document::Reference>;
    fn inline_codes(&self) -> alloc::vec::Vec<alloc::string::String>;
}
#[rustfmt::skip]
pub trait Outlinable {
    fn outlined(&self, input: i64) -> alloc::vec::Vec<super::document::Outline>;
}
#[rustfmt::skip]
pub trait Editable {
    fn apply(
        &mut self,
        input: PendingEdit,
    ) -> core::option::Option<super::document::EditRefusal>;
}
#[rustfmt::skip]
const _: () = {
    fn assert_sourcelines_quotable<T: Quotable>() {}
    let _ = assert_sourcelines_quotable::<SourceLines>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_frontlines_frontmatterreadable<T: FrontMatterReadable>() {}
    let _ = assert_frontlines_frontmatterreadable::<FrontLines>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_document_placeable<T: Placeable>() {}
    let _ = assert_document_placeable::<super::document::Document>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_place_relatable<T: Relatable>() {}
    let _ = assert_place_relatable::<super::document::Place>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_block_textual<T: Textual>() {}
    let _ = assert_block_textual::<super::document::Block>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_text_searchable<T: Searchable>() {}
    let _ = assert_text_searchable::<super::document::Text>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_programminglanguage_spellable<T: Spellable>() {}
    let _ = assert_programminglanguage_spellable::<super::document::ProgrammingLanguage>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_placement_spellable<T: Spellable>() {}
    let _ = assert_placement_spellable::<super::module::Placement>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_pieces_nestable<T: Nestable>() {}
    let _ = assert_pieces_nestable::<Pieces>;
};
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-6925956323081159018i64),
    &[super::document::DIGEST, super::markdown::DIGEST, super::module::DIGEST],
);
