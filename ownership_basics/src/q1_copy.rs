fn next_number(number: u32) -> u32 {
    number + 1
}

pub fn original_and_next(_number: u32) -> (u32, u32) {
    (_number, next_number(_number))
}

#[cfg(test)]
mod tests {
    use super::original_and_next;

    #[test]
    fn returns_original_number_and_successor() {
        assert_eq!(original_and_next(7), (7, 8));
    }

    #[test]
    fn handles_zero_and_largest_allowed_number() {
        assert_eq!(original_and_next(0), (0, 1));
        assert_eq!(original_and_next(u32::MAX - 1), (u32::MAX - 1, u32::MAX));
    }
}
