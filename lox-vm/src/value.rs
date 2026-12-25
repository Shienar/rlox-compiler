pub type Value = f64;

pub struct ValueArray {
    array: Vec<Value>
}

impl ValueArray {
    pub fn new() -> Self {
        Self {
            array: Vec::new()
        }
    }

    pub fn write(&mut self, value: Value) {
        self.array.push(value);
    }

    pub fn get(&self, index: usize) -> Option<&Value> {
        self.array.get(index)
    }

    pub fn count(&self) -> usize {
        self.array.len()
    }

    pub fn clear(&mut self) {
        self.array.clear();
    }
}