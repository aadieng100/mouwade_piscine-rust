pub fn factorial(num: u64) -> u64 {
    let mut cal_factorielle:u64 = num;
    for i in 1..num{
        cal_factorielle*=i
    }
    cal_factorielle
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = factorial(6);
        assert_eq!(result, 720);
    }
}
