pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_two_numbers_equals_to_their_sum() {
        assert_eq!(add(1, 2), 3);
    }
}
