#[derive(Copy, Clone)]
pub struct Collatz {
    pub v: u64,
}
impl Iterator for Collatz {
    type Item = Collatz;
    fn next(&mut self) -> Option<Self::Item> {
        if self.v == 1 {
            None
        } else {
            let c = self.clone();
            let n = if self.v % 2 == 0 {
                self.v / 2
            } else {
                3 * self.v + 1
            };
            self.v = n;
            Some(c)
        }
    }
}
impl Collatz {
    pub fn new(v: u64) -> Self {
        Collatz { v }
    }
}
pub fn collatz(n: u64) -> usize {
    let mut collatz = Collatz::new(n);
    let mut steps = 0;
    while let Some(_) = collatz.next() {
        steps += 1;
    }
    steps
}
