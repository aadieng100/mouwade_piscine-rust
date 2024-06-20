#[derive(Debug)]
pub struct Numbers<'a> {
    numbers: &'a [u32],
}
impl<'a> Numbers<'a> {
    pub fn new(numbers: &'a [u32]) -> Self {
        Self { numbers }
    }
    pub fn list(&self) -> &'a [u32] {
        self.numbers
    }
    pub fn latest(&self) -> Option<u32> {
        self.numbers.last().copied()
    }
    pub fn highest(&self) -> Option<u32> {
        self.numbers.iter().max().copied()
    }
    pub fn highest_three(&self) -> Vec<u32> {
        let mut numbers = self.numbers.to_vec();
        numbers.sort_unstable();
        numbers.iter().rev().take(3).copied().collect()
    }
}