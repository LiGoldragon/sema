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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct InlineMarkdown(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for InlineMarkdown {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub struct RenderedOutline {
    pub inline_markdown: InlineMarkdown,
    #[rkyv(omit_bounds)]
    pub rendered_outline_vector: alloc::vec::Vec<RenderedOutline>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RenderedPlace(pub alloc::vec::Vec<InlineMarkdown>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct MarkdownBlock(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for MarkdownBlock {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RenderedHit {
    pub rendered_place: RenderedPlace,
    pub markdown_block: MarkdownBlock,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum PlaceRefusal {
    NoSuchSection(RenderedPlace),
    AmbiguousSection(RenderedPlace),
}
#[rustfmt::skip]
pub trait InlineRenderable {
    fn inline(&self) -> InlineMarkdown;
}
#[rustfmt::skip]
pub trait OutlineRenderable {
    fn rendered_outline(&self) -> RenderedOutline;
}
#[rustfmt::skip]
pub trait PlaceRenderable {
    fn rendered_place(&self) -> RenderedPlace;
}
#[rustfmt::skip]
pub trait HitRenderable {
    fn rendered_hit(&self) -> RenderedHit;
}
#[rustfmt::skip]
pub trait PlaceResolvable {
    fn resolved(
        &self,
        input: RenderedPlace,
    ) -> core::result::Result<super::document::Place, PlaceRefusal>;
}
#[rustfmt::skip]
const _: () = {
    fn assert_text_inlinerenderable<T: InlineRenderable>() {}
    let _ = assert_text_inlinerenderable::<super::document::Text>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_outline_outlinerenderable<T: OutlineRenderable>() {}
    let _ = assert_outline_outlinerenderable::<super::document::Outline>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_place_placerenderable<T: PlaceRenderable>() {}
    let _ = assert_place_placerenderable::<super::document::Place>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_hit_hitrenderable<T: HitRenderable>() {}
    let _ = assert_hit_hitrenderable::<super::document::Hit>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_document_placeresolvable<T: PlaceResolvable>() {}
    let _ = assert_document_placeresolvable::<super::document::Document>;
};
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-2533052076825415647i64),
    &[super::document::DIGEST],
);
