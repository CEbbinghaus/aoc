use std::{
    collections::{
        BTreeMap,
        btree_map::{IterMut, ValuesMut},
    },
    ops::{Add, Div, DivAssign, Mul, Neg, Sub},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fraction(isize, isize);

impl TryFrom<Fraction> for isize {
    type Error = String;
    fn try_from(value: Fraction) -> Result<Self, Self::Error> {
        if value.1 == 1 {
            return Ok(value.0);
        }

        Err(format!("{:?} cannot be represented as isize", value))
    }
}

impl Add for Fraction {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.1 + rhs.0 * self.1, self.1 * rhs.1)
    }
}

impl Mul for Fraction {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.0, self.1 * rhs.1)
    }
}

impl Sub for Fraction {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.1 - rhs.0 * self.1, self.1 * rhs.1)
    }
}

impl Div for Fraction {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Fraction::new(self.0 * rhs.1, self.1 * rhs.0)
    }
}

impl DivAssign for Fraction {
    fn div_assign(&mut self, rhs: Self) {
        self.0 *= rhs.1;
        self.1 *= rhs.0;
        *self = self.simplify();
    }
}

impl Neg for Fraction {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Fraction(-self.0, self.1).simplify()
    }
}

impl Fraction {
    pub fn new(num: isize, den: isize) -> Self {
        assert!(den != 0, "zero denominator");
        let gcd = Self::gcd(num.abs(), den.abs()).max(1) * den.signum();
        Fraction(num / gcd, den / gcd)
    }

    pub fn simplify(self) -> Self {
        let gcd = Self::gcd(self.0.abs(), self.1.abs()).max(1) * self.1.signum();
        Self(self.0 / gcd, self.1 / gcd)
    }

    pub fn gcd(mut a: isize, mut b: isize) -> isize {
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        a
    }
}

pub struct Term<'a>(&'a str, Fraction);

impl<'a> Term<'a> {
    pub fn variable(&self) -> &'a str {
        self.0
    }

    pub fn fraction(&self) -> Fraction {
        self.1
    }
}

#[derive(Clone, Debug)]
pub struct Equation<'a>(BTreeMap<&'a str, Fraction>, Fraction);

impl<'a> Equation<'a> {
    pub fn new(terms: impl IntoIterator<Item = (&'a str, Fraction)>, constant: Fraction) -> Self {
        Equation(terms.into_iter().collect(), constant)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn first_term(&self) -> Option<Term<'a>> {
        self.0
            .iter()
            .next()
            .map(|(id, fraction)| Term(id, *fraction))
    }

    pub fn has_variable(&self, id: &str) -> bool {
        self.0.contains_key(id)
    }

    pub fn get_fraction(&self, id: &str) -> Option<Fraction> {
        self.0.get(id).copied()
    }

    #[allow(unused)]
    pub fn terms(&self) -> Vec<Term<'a>> {
        self.0.iter().map(|(v, f)| Term(v, *f)).collect()
    }

    pub fn term_map(&self) -> BTreeMap<&'a str, Fraction> {
        self.0.clone()
    }

    pub fn constant(&self) -> Fraction {
        self.1
    }

    pub fn set_constant(&mut self, fraction: Fraction) {
        self.1 = fraction;
    }

    #[allow(unused)]
    pub fn variables(&self) -> &BTreeMap<&'a str, Fraction> {
        &self.0
    }

    pub fn variables_mut(&mut self) -> IterMut<'_, &'a str, Fraction> {
        self.0.iter_mut()
    }

    pub fn fractions_mut(&mut self) -> ValuesMut<'_, &'a str, Fraction> {
        self.0.values_mut()
    }

    pub fn insert_term(&mut self, id: &'a str, fract: Fraction) -> Option<Fraction> {
        self.0.insert(id, fract)
    }

    pub fn eliminate_dead_variables(&mut self) {
        self.0.retain(|_, &mut term| term != Fraction(0, 1))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(Fraction(1, 2) + Fraction(1, 2), Fraction(1, 1));
        assert_eq!(Fraction(1, 3) + Fraction(1, 6), Fraction(1, 2));
        assert_eq!(Fraction(1, 2) + Fraction(-1, 2), Fraction(0, 1));
        assert_eq!(Fraction(2, 3) + Fraction(3, 4), Fraction(17, 12));
    }

    #[test]
    fn test_sub() {
        assert_eq!(Fraction(3, 4) - Fraction(1, 4), Fraction(1, 2));
        assert_eq!(Fraction(1, 3) - Fraction(1, 2), Fraction(-1, 6));
    }

    #[test]
    fn test_mul() {
        assert_eq!(Fraction(2, 3) * Fraction(3, 4), Fraction(1, 2));
        assert_eq!(Fraction(-1, 3) * Fraction(3, 1), Fraction(-1, 1));
        assert_eq!(Fraction(5, 6) * Fraction(0, 1), Fraction(0, 1));
    }

    #[test]
    fn test_div() {
        assert_eq!(Fraction(1, 2) / Fraction(1, 4), Fraction(2, 1));
        assert_eq!(Fraction(2, 3) / Fraction(4, 3), Fraction(1, 2));
        assert_eq!(Fraction(-3, 4) / Fraction(3, 8), Fraction(-2, 1));
    }

    #[test]
    fn test_reduce() {
        assert_eq!(Fraction::new(4, 6), Fraction(2, 3));
        assert_eq!(Fraction::new(6, 4), Fraction(3, 2));
        assert_eq!(Fraction::new(-4, 6), Fraction(-2, 3));
        assert_eq!(Fraction::new(4, -6), Fraction(-2, 3));
        assert_eq!(Fraction::new(-4, -6), Fraction(2, 3));
        assert_eq!(Fraction::new(1, -2), Fraction(-1, 2));
        assert_eq!(Fraction::new(0, 1), Fraction(0, 1));
        assert_eq!(Fraction::new(0, 200), Fraction(0, 1));
        assert_eq!(Fraction::new(0, -225), Fraction(0, 1));
    }

    #[test]
    fn test_neg() {
        assert_eq!(-Fraction(1, 2), Fraction(-1, 2));
        assert_eq!(-Fraction(-1, 2), Fraction(1, 2));
        assert_eq!(-Fraction(0, 1), Fraction(0, 1));
    }
}
