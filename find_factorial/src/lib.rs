pub fn factorial(num: u64) -> u64 {

        let mut cal_factorielle:u64 = num;
    if num ==0 || num==1{
        cal_factorielle=1;
    }else{
    for i in 1..num{
        cal_factorielle*=i
    }
    }
    
    cal_factorielle
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = factorial(1);
        assert_eq!(result, 1);
    }
}
