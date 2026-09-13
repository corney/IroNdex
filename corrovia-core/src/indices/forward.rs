use crate::domain::DocumentId;
use crate::domain::ValueIdx;

pub trait ForwardIndex {
    fn value(&self, id: DocumentId) -> ValueIdx;
}

pub struct ForwardIndexImpl {
    pub(crate) values: Vec<ValueIdx>,
}

impl ForwardIndexImpl {
    pub fn new(values: Vec<ValueIdx>) -> ForwardIndexImpl {
        ForwardIndexImpl { values: values }
    }
}

impl ForwardIndex for ForwardIndexImpl {
    fn value(&self, id: DocumentId) -> ValueIdx {
        self.values[id.id]
    }
}

pub trait MultiForwardIndex {
    fn values(&self, id: DocumentId) -> &[ValueIdx];
}

pub struct MultiForwardIndexImpl {
    offsets: Vec<usize>,
    values: Vec<ValueIdx>,
}

impl MultiForwardIndex for MultiForwardIndexImpl {
    fn values(&self, id: DocumentId) -> &[ValueIdx] {
        let left = if id.id == 0 {
            0
        } else {
            self.offsets[id.id - 1]
        };
        let right = self.offsets[id.id];
        &self.values[left..right]
    }
}
