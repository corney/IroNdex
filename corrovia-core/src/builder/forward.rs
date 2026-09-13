use super::RefIdx;
use crate::domain::{DocumentId, ValueIdx};
use crate::indices::ForwardIndexImpl;

pub trait ForwardIndexBuilder {
    fn insert(&mut self, id: DocumentId, meta: RefIdx);
    fn build(&mut self, translation: Vec<ValueIdx>) -> ForwardIndexImpl;
}

pub trait MultiForwardIndexBuilder {
    fn insert(&mut self, id: DocumentId, metas: &[RefIdx]);
    fn build(&mut self, translation: Vec<ValueIdx>) -> ForwardIndexImpl;
}

pub struct ForwardIndexBuilderImpl {
    metas: Vec<RefIdx>,
}

impl ForwardIndexBuilderImpl {
    pub fn new() -> ForwardIndexBuilderImpl {
        ForwardIndexBuilderImpl { metas: Vec::new() }
    }
}

impl ForwardIndexBuilder for ForwardIndexBuilderImpl {
    fn insert(&mut self, id: DocumentId, meta: RefIdx) {
        if self.metas.len() <= id.id {
            let _ = &self.metas.resize_with(id.id + 1, Default::default);
        }
        (&mut self.metas)[id.id] = meta;
    }

    fn build(&mut self, translation: Vec<ValueIdx>) -> ForwardIndexImpl {
        let len = translation.len();
        assert_eq!(len, self.metas.len());
        let mut index: Vec<ValueIdx> = Vec::with_capacity(len);
        index.resize_with(len, Default::default);
        for i in 0..len {
            let meta = self.metas[i];
            let idx = translation[meta.idx];
            index[i] = idx;
        }

        ForwardIndexImpl::new(index)
    }
}

#[test]
fn test_builder_ui64() {
    let mut builder = ForwardIndexBuilderImpl::new();

    builder.insert(DocumentId::new(1), RefIdx::new(1));
    builder.insert(DocumentId::new(0), RefIdx::new(2));
    builder.insert(DocumentId::new(3), RefIdx::new(3));
    builder.insert(DocumentId::new(2), RefIdx::new(1));

    let translation = vec![
        ValueIdx::new(2),
        ValueIdx::new(1),
        ValueIdx::new(3),
        ValueIdx::new(0),
    ];

    let forward = builder.build(translation);

    assert_eq!(
        forward.values,
        vec![
            ValueIdx::new(3),
            ValueIdx::new(1),
            ValueIdx::new(1),
            ValueIdx::new(0),
        ]
    );
}
