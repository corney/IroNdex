use std::collections::BTreeMap;

use super::RefIdx;
use crate::domain::ValueIdx;
use crate::encoders::ValueEncoder;

pub trait ValueEncoderBuilder<T>
where
    T: PartialEq + PartialOrd + Clone + Default,
{
    fn insert(&mut self, value: T) -> RefIdx;

    fn build(&mut self, usages: &[RefIdx]) -> (Vec<ValueIdx>, ValueEncoder<T>);
}

/**
 * TODO нужно разделить имплементации для примитивных типов и для ссылочных типов
 * PrimitiveValueEncoderBuilder
 * ByteArrayValueEncoderBuilder
 * StrValueEncoderBuilder
 */

struct PrimitiveValueEncoderBuilder<T>
where
    T: Eq + Ord + Clone + Default,
{
    values: BTreeMap<T, RefIdx>,
    next_idx: usize,
}

impl<T> PrimitiveValueEncoderBuilder<T>
where
    T: Eq + Ord + Clone + Copy + Default,
{
    pub fn new() -> PrimitiveValueEncoderBuilder<T> {
        let map: BTreeMap<T, RefIdx> = BTreeMap::new();
        PrimitiveValueEncoderBuilder {
            values: map,
            next_idx: 0,
        }
    }

    fn apply_references(&self, references: Vec<i32>) -> (Vec<T>, Vec<T>, Vec<ValueIdx>) {
        let mut not_used = Vec::new();
        let mut used = Vec::with_capacity(self.next_idx);
        let mut ref_to_value_idx: Vec<ValueIdx> = Vec::with_capacity(self.next_idx);
        ref_to_value_idx.resize(self.next_idx, ValueIdx::NOT_FOUND);

        let map = &(self.values);
        let iter = map.iter();
        let mut actual = 0;

        iter.for_each(|(value, _ref)| {
            if references[_ref.idx] > 0 {
                used.push(*value);
                ref_to_value_idx[_ref.idx] = ValueIdx::new(actual);
                actual += 1;
            } else {
                not_used.push(*value);
                ref_to_value_idx[_ref.idx] = ValueIdx::NOT_FOUND;
            }
        });
        (not_used, used, ref_to_value_idx)
    }
}

impl<T> ValueEncoderBuilder<T> for PrimitiveValueEncoderBuilder<T>
where
    T: Eq + Ord + Clone + Copy + Default,
{
    fn insert(&mut self, key: T) -> RefIdx {
        match self.values.get(&key) {
            Some(_ref) => *_ref,
            None => {
                let _ref = RefIdx::new(self.next_idx);
                self.next_idx += 1;
                self.values.insert(key, _ref);

                _ref
            }
        }
    }

    fn build(&mut self, usages: &[RefIdx]) -> (Vec<ValueIdx>, ValueEncoder<T>) {
        let mut references: Vec<i32> = Vec::with_capacity(self.next_idx);
        references.resize(self.next_idx, 0);

        //  First stage: count the number of times the values ​​are used
        usages.iter().for_each(|_ref| {
            references[_ref.idx] += 1;
        });

        let (not_used, used, ref_to_value_idx) = self.apply_references(references);

        {
            let map = &mut (self.values);
            not_used.iter().for_each(|value| {
                map.remove(&value);
            });
        }

        let encoder: ValueEncoder<T> = ValueEncoder::new(used);
        (ref_to_value_idx, encoder)
    }
}

#[test]
fn test_builder_ui64() {
    let mut builder: PrimitiveValueEncoderBuilder<u64> = PrimitiveValueEncoderBuilder::new();
    let ref1 = builder.insert(1);

    let ref2 = builder.insert(0);
    let ref3 = builder.insert(1);
    let ref4 = builder.insert(8);
    let ref5 = builder.insert(9);
    assert_eq!(ref1.idx, 0);
    assert_eq!(ref2.idx, 1);
    assert_eq!(ref3.idx, 0);
    assert_eq!(ref4.idx, 2);
    assert_eq!(ref5.idx, 3);

    let usages = vec![RefIdx::new(1), RefIdx::new(0), RefIdx::new(3)];

    let (ref_to_value_idx, encoder) = builder.build(usages.as_slice());
    assert_eq!(encoder.data, vec!(0, 1, 9));
    assert_eq!(
        ref_to_value_idx,
        vec!(
            ValueIdx::new(1),
            ValueIdx::new(0),
            ValueIdx::NOT_FOUND,
            ValueIdx::new(2)
        )
    );

    let ref6 = builder.insert(7);
    let ref7 = builder.insert(11);
    let usages = vec![
        RefIdx::new(1),
        RefIdx::new(0),
        RefIdx::new(3),
        RefIdx::new(4),
        RefIdx::new(5),
    ];
    assert_eq!(ref6.idx, 4);
    assert_eq!(ref7.idx, 5);
    let (ref_to_value_idx, encoder) = builder.build(usages.as_slice());
    assert_eq!(encoder.data, vec!(0, 1, 7, 9, 11));
    assert_eq!(
        ref_to_value_idx,
        vec!(
            ValueIdx::new(1),
            ValueIdx::new(0),
            ValueIdx::NOT_FOUND,
            ValueIdx::new(3),
            ValueIdx::new(2),
            ValueIdx::new(4),
        )
    );
}
