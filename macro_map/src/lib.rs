#[macro_export]
macro_rules! hash_map {
    // Match an empty list
    () => {
        ::std::collections::HashMap::new()
    };
    // Match single key-value pair without a trailing comma
    ($key:expr => $value:expr) => {
        {
            let mut map = ::std::collections::HashMap::new();
            map.insert($key, $value);
            map
        }
    };
    // Match single key-value pair with a trailing comma
    ($key:expr => $value:expr,) => {
        hash_map!($key => $value)
    };
    // Match multiple key-value pairs without a trailing comma
    ($($key:expr => $value:expr),*) => {
        {
            let mut map = ::std::collections::HashMap::new();
            $(
                map.insert($key, $value);
            )*
            map
        }
    };
    // Match multiple key-value pairs with a trailing comma
    ($($key:expr => $value:expr),*,) => {
        hash_map!($($key => $value),*)
    };
}
