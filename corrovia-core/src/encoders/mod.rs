use crate::domain::ValueIdx;

pub trait ValueStorage<T>
where
    T: PartialEq + PartialOrd + Clone + Default,
{
    fn value(&self, id: ValueIdx) -> T;
}

pub trait ValueLookup<T>
where
    T: PartialEq + PartialOrd + Clone + Default,
{
    fn lookup(&self, t: T) -> ValueIdx;
}

pub(crate) struct ValueEncoder<T>
where
    T: PartialEq + PartialOrd + Clone + Default,
{
    pub data: Vec<T>,
}

impl<T> ValueEncoder<T>
where
    T: PartialEq + PartialOrd + Clone + Default,
{
    pub(crate) fn new(data: Vec<T>) -> ValueEncoder<T> {
        ValueEncoder { data: data }
    }

    fn binary_search(&self, key: T, start: usize, end: usize) -> i32 {
        let mut low = start;
        let mut high = end - 1;

        while low <= high {
            let mid = low + high >> 1;

            if self.data[mid] == key {
                return mid as i32;
            } else if self.data[mid] < key {
                low = mid + 1
            } else {
                high = mid - 1
            }
        }

        -(low as i32 + 1)
    }
}

impl<T> ValueStorage<T> for ValueEncoder<T>
where
    T: PartialEq + PartialOrd + Clone + Default,
{
    fn value(&self, id: ValueIdx) -> T {
        self.data[id.id].clone()
    }
}

impl<T> ValueLookup<T> for ValueEncoder<T>
where
    T: PartialEq + PartialOrd + Clone + Default,
{
    fn lookup(&self, t: T) -> ValueIdx {
        let i = self.binary_search(t, 0, self.data.len());
        if i > 0 {
            ValueIdx::new(i as usize)
        } else {
            ValueIdx::NOT_FOUND
        }
    }
}
