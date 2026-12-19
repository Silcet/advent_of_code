#[derive(Default, Debug)]
pub struct BoundedI32<const LOW: i32, const HIGH: i32> {
    pub value: i32,
    pub wraps: i32,
}

impl<const LOW: i32, const HIGH: i32> BoundedI32<{ LOW }, { HIGH }> {
    pub const RANGE: i32 = HIGH - LOW + 1;

    pub fn new(n: i32) -> Self {
        match (n > HIGH, n < LOW) {
            (true, false) => Self {
                value: n % Self::RANGE,
                wraps: n / Self::RANGE,
            },
            (false, true) => Self {
                value: (n % Self::RANGE) + Self::RANGE,
                wraps: 1 + (n / Self::RANGE).abs(),
            },
            _ => Self { value: n, wraps: 0 },
        }
    }

    fn new_with_wraps(n: i32, wraps: i32) -> Self {
        let mut bi32 = Self::new(n);
        bi32.wraps += wraps;
        bi32
    }
}

impl<const LOW: i32, const HIGH: i32> std::ops::Add<i32> for BoundedI32<{ LOW }, { HIGH }> {
    type Output = Self;
    fn add(self, rhs: i32) -> Self::Output {
        Self::new_with_wraps(self.value + rhs, self.wraps)
    }
}

impl<const LOW: i32, const HIGH: i32> std::ops::Sub<i32> for BoundedI32<{ LOW }, { HIGH }> {
    type Output = Self;
    fn sub(self, rhs: i32) -> Self::Output {
        Self::new_with_wraps(self.value - rhs, self.wraps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_i32_normal_creation() {
        let value = 10;
        let normal = BoundedI32::<0, 99>::new(value);
        assert_eq!(normal.value, value);
        assert_eq!(normal.wraps, 0);
        let value = 99;
        let normal = BoundedI32::<0, 99>::new(value);
        assert_eq!(normal.value, value);
        assert_eq!(normal.wraps, 0);
        let value = 0;
        let normal = BoundedI32::<0, 99>::new(value);
        assert_eq!(normal.value, value);
        assert_eq!(normal.wraps, 0);
    }

    #[test]
    fn bounded_i32_overshoot_creation() {
        let value = 110;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value - 100));
        assert_eq!(overshoot.wraps, 1);
        let value = 210;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value - 200));
        assert_eq!(overshoot.wraps, 2);
        let value = 100;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value - 100));
        assert_eq!(overshoot.wraps, 1);
        let value = 101;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value - 100));
        assert_eq!(overshoot.wraps, 1);
    }

    #[test]
    fn bounded_i32_undershoot_creation() {
        println!("-1%100={}", -1 % 100);
        println!("-110%100={}", -110 % 100);
        let value = -10;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value + 100));
        assert_eq!(overshoot.wraps, 1);
        let value = -110;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value + 200));
        assert_eq!(overshoot.wraps, 2);
        let value = -1;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value + 100));
        assert_eq!(overshoot.wraps, 1);
        let value = -2;
        let overshoot = BoundedI32::<0, 99>::new(value);
        assert_eq!(overshoot.value, (value + 100));
        assert_eq!(overshoot.wraps, 1);
    }

    #[test]
    fn add_normal() {
        let base = 10;
        let value = 10;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal + value;
        assert_eq!(added.value, base + value);
        assert_eq!(added.wraps, 0);
        let base = 10;
        let value = 89;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal + value;
        assert_eq!(added.value, base + value);
        assert_eq!(added.wraps, 0);
        let base = 0;
        let value = 0;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal + value;
        assert_eq!(added.value, base + value);
        assert_eq!(added.wraps, 0);
    }

    #[test]
    fn add_overflow() {
        let base = 0;
        let value = 100;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal + value;
        assert_eq!(added.value, base + value - 100);
        assert_eq!(added.wraps, 1);
        let base = 0;
        let value = 202;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal + value;
        assert_eq!(added.value, 2);
        assert_eq!(added.wraps, 2);
        let base = 10;
        let value = 99;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal + value;
        assert_eq!(added.value, base + value - 100);
        assert_eq!(added.wraps, 1);
        let base = 10;
        let value = 200;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal + value;
        assert_eq!(added.value, base + value - 200);
        assert_eq!(added.wraps, 2);
    }

    #[test]
    fn sub_normal() {
        let base = 10;
        let value = 10;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, base - value);
        assert_eq!(added.wraps, 0);
        let base = 89;
        let value = 10;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, base - value);
        assert_eq!(added.wraps, 0);
        let base = 0;
        let value = 0;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, base - value);
        assert_eq!(added.wraps, 0);
    }

    #[test]
    fn sub_overflow() {
        let base = 0;
        let value = 89;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, base - value + 100);
        assert_eq!(added.wraps, 1);
        let base = 10;
        let value = 99;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, base - value + 100);
        assert_eq!(added.wraps, 1);
        let base = 10;
        let value = 200;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, base - value + 200);
        assert_eq!(added.wraps, 2);
        let base = 0;
        let value = 100;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, 0);
        assert_eq!(added.wraps, 1);
        let base = 0;
        let value = 101;
        let normal = BoundedI32::<0, 99>::new(base);
        let added = normal - value;
        assert_eq!(added.value, 99);
        assert_eq!(added.wraps, 2);
    }
}
