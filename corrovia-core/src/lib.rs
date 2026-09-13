#![allow(dead_code)]

pub mod builder;
pub mod database;
pub mod domain;
pub mod encoders;
pub mod indices;

#[cfg(test)]
mod tests {
    use crate::domain::DocumentId;
    use crate::domain::ValueIdx;
    use crate::indices::ForwardIndex;
    use crate::indices::ForwardIndexImpl;

    #[test]
    fn it_works() {
        let sample = ForwardIndexImpl {
            values: vec![ValueIdx::new(1), ValueIdx::new(0)],
        };
        let result = sample.value(DocumentId::new(1));
        assert_eq!(result, ValueIdx::new(0));
    }

    #[test]
    fn test_builder() {
        use crate::builder::Builder;
    }
}
