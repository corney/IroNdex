pub(crate) mod encoder;
pub(crate) mod forward;

use std::fmt::Error;
extern crate void;
use void::Void;

use crate::domain::Document;

pub trait Builder<'a, T>
where
    T: Eq + Ord + Clone,
{
    fn upsert(&self, document: Document<'a, T>) -> Result<Void, Error>;
    fn delete(&self, pk: T) -> Result<Void, Error>;
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Default)]
pub(crate) struct RefIdx {
    idx: usize,
}

impl RefIdx {
    fn new(idx: usize) -> RefIdx {
        RefIdx { idx }
    }
}
