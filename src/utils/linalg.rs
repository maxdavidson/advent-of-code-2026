//! Small const-generic linear algebra shared between days.

use std::array;
use std::iter::Sum;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// An `R`×`C` matrix, stored column-major as `C` columns of `R` entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Matrix<T, const R: usize, const C: usize>(pub [[T; R]; C]);

/// A column vector: a matrix with a single column.
pub type Vector<T, const N: usize> = Matrix<T, N, 1>;

impl<T, const R: usize, const C: usize> Matrix<T, R, C> {
  pub fn from_columns(columns: [Vector<T, R>; C]) -> Self {
    Self(columns.map(|Matrix([column])| column))
  }
}

impl<T, const N: usize> From<[T; N]> for Vector<T, N> {
  fn from(components: [T; N]) -> Self {
    Self([components])
  }
}

impl<T, const N: usize> From<Vector<T, N>> for [T; N] {
  fn from(Matrix([components]): Vector<T, N>) -> Self {
    components
  }
}

impl<T: Copy + Mul<Output = T> + Sub<Output = T>> Vector<T, 2> {
  /// 2D cross product (z-component), i.e. `det([self | rhs])`.
  pub fn cross(self, rhs: Self) -> T {
    let (Self([[a, b]]), Self([[c, d]])) = (self, rhs);

    a * d - b * c
  }
}

impl<T: Copy + Mul<Output = T> + Sub<Output = T>> Matrix<T, 2, 2> {
  pub fn det(self) -> T {
    let Self([a, b]) = self;

    Vector::from(a).cross(Vector::from(b))
  }
}

impl<T: Neg<Output = T>> Matrix<T, 2, 2> {
  /// `adj(M)`, so that `M · adj(M) = det(M) · I`.
  pub fn adjugate(self) -> Self {
    let Self([[a, c], [b, d]]) = self;

    Self([[d, -c], [-b, a]])
  }
}

impl<T: Copy + Add<Output = T>, const R: usize, const C: usize> Add
  for Matrix<T, R, C>
{
  type Output = Self;

  fn add(self, rhs: Self) -> Self {
    Self(array::from_fn(|c| {
      array::from_fn(|r| self.0[c][r] + rhs.0[c][r])
    }))
  }
}

impl<T: Copy + Sub<Output = T>, const R: usize, const C: usize> Sub
  for Matrix<T, R, C>
{
  type Output = Self;

  fn sub(self, rhs: Self) -> Self {
    Self(array::from_fn(|c| {
      array::from_fn(|r| self.0[c][r] - rhs.0[c][r])
    }))
  }
}

impl<T: Copy + Div<Output = T>, const R: usize, const C: usize> Div<T>
  for Matrix<T, R, C>
{
  type Output = Self;

  fn div(self, rhs: T) -> Self {
    Self(self.0.map(|column| column.map(|x| x / rhs)))
  }
}

impl<T, const R: usize, const K: usize, const C: usize> Mul<Matrix<T, K, C>>
  for Matrix<T, R, K>
where
  T: Copy + Mul<Output = T> + Sum,
{
  type Output = Matrix<T, R, C>;

  fn mul(self, rhs: Matrix<T, K, C>) -> Matrix<T, R, C> {
    Matrix(array::from_fn(|c| {
      array::from_fn(|r| (0..K).map(|k| self.0[k][r] * rhs.0[c][k]).sum())
    }))
  }
}
