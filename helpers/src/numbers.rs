use std::iter::successors;

/// Return an iterator over all digits in the given number. So 123 returns 1, 2 and 3 (in this order)
pub fn digits(n: usize) -> impl Iterator<Item = usize> {
    let start = 10usize.pow(n.checked_ilog10().unwrap_or(0));
    successors(Some(start), |&t| (t >= 10).then_some(t / 10)).map(move |t| (n / t) % 10)
}

/// Transform a number to its octal representation
pub fn to_oct(mut n: usize) -> usize {
    let mut res = 0;
    let mut i = 1;

    while n > 0 {
        res += (n % 8) * i;
        n /= 8;
        i *= 10;
    }

    res
}
