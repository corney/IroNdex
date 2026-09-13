#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct DocumentId {
    pub(crate) id: usize,
}

impl DocumentId {
    pub fn new(id: usize) -> DocumentId {
        DocumentId { id: id }
    }
    pub const NOT_FOUND: DocumentId = DocumentId { id: 0xFFFFFFFF };
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Default)]
pub struct ValueIdx {
    pub(crate) id: usize,
}

impl ValueIdx {
    pub fn new(id: usize) -> ValueIdx {
        ValueIdx { id: id }
    }
    pub const NOT_FOUND: ValueIdx = ValueIdx { id: 0xFFFFFFFF };
}

pub enum Scalar<'a> {
    U64(u64),
    I64(i64),
    U32(u32),
    I32(i32),
    U16(u16),
    I16(i16),
    U8(u8),
    I8(i8),
    F32(f32),
    F64(f64),
    STR(&'a str),
    BYTES(&'a [u8]),
}

pub enum Field<'a> {
    SCALAR(Scalar<'a>),
    SET(&'a [Scalar<'a>]),
}

use std::iter::Map;
pub struct Document<'a, T>
where
    T: Eq + Ord + Clone,
{
    pk: T,
    fields: Map<&'a str, Field<'a>>,
}
