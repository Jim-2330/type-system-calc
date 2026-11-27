#![recursion_limit = "256"]
use std::marker::PhantomData;

// defining
struct N0;
struct Succ<N>(PhantomData<N>);
type N1 = Succ<N0>;
type N2 = Succ<N1>;
type N3 = Succ<N2>;
type N4 = Succ<N3>;
type N5 = Succ<N4>;
type N6 = Succ<N5>;
type N7 = Succ<N6>;
type N8 = Succ<N7>;
type N9 = Succ<N8>;
type N10 = Succ<N9>;

trait Add<Rhs> {
    type Output;
}

struct Less;
struct Equal;
struct Greater;

trait Cmp<Rhs> {
    type Output;
}

trait Minus<Rhs> {
    type Output;
}

trait Times<Rhs> {
    type Output;
}

trait Divide<Rhs> {
    type Output;
}

trait DivHelper<Rhs, CmpRes> {
    type Output;
}

// adding
impl<Rhs> Add<Rhs> for N0 {
    type Output = Rhs;
}
impl<A> Add<N0> for Succ<A> {
    type Output = Succ<A>;
}

impl<A, B> Add<Succ<B>> for Succ<A>
where
    A: Add<B>,
{
    type Output = Succ<Succ<<A as Add<B>>::Output>>;
}

// comparing

impl Cmp<N0> for N0 {
    type Output = Equal;
}

impl<N> Cmp<Succ<N>> for N0 {
    type Output = Less;
}

impl<N> Cmp<N0> for Succ<N> {
    type Output = Greater;
}

impl<A, B> Cmp<Succ<B>> for Succ<A>
where
    A: Cmp<B>,
{
    type Output = <A as Cmp<B>>::Output;
}

// Minus

impl<A, B> Minus<Succ<B>> for Succ<A>
where
    A: Minus<B>,
{
    type Output = <A as Minus<B>>::Output;
}

impl<A> Minus<Succ<A>> for N0 {
    type Output = Succ<A>;
}

impl<A> Minus<N0> for Succ<A> {
    type Output = Succ<A>;
}

// Times

impl<A> Times<A> for N0 {
    type Output = N0;
}

impl<A> Times<N0> for Succ<A> {
    type Output = N0;
}

impl<A, B> Times<Succ<B>> for Succ<A>
where
    Succ<A>: Times<B>,
    <Succ<A> as Times<B>>::Output: Add<Succ<A>>,
{
    type Output = <<Succ<A> as Times<B>>::Output as Add<Succ<A>>>::Output;
}

// Divide

impl<A, B> Divide<Succ<B>> for Succ<A>
where
    Succ<A>: Cmp<Succ<B>>,
    Succ<A>: DivHelper<Succ<B>, <Succ<A> as Cmp<Succ<B>>>::Output>,
{
    type Output = <Succ<A> as DivHelper<Succ<B>, <Succ<A> as Cmp<Succ<B>>>::Output>>::Output;
}

impl<A, B> DivHelper<A, Less> for Succ<B> {
    type Output = N0;
}

impl<A, B> DivHelper<A, Equal> for Succ<B> {
    type Output = Succ<N0>;
}

impl<A, B> DivHelper<A, Greater> for Succ<B>
where
    Succ<B>: Minus<A>,
    <Succ<B> as Minus<A>>::Output: Divide<A>,
{
    type Output = Succ<<<Succ<B> as Minus<A>>::Output as Divide<A>>::Output>;
}

// assert
trait Same<T> {}
impl<T> Same<T> for T {}
fn assert_same<A: Same<B>, B>() {}

fn check() {
    // 加法
    assert_same::<<N1 as Add<N1>>::Output, N2>();
    assert_same::<<N3 as Add<N2>>::Output, N5>();
    // 比较
    assert_same::<<N2 as Cmp<N3>>::Output, Less>();
    // 减法
    assert_same::<<N5 as Minus<N2>>::Output, N3>();
    // 乘法
    assert_same::<<N2 as Times<N3>>::Output, N6>();
    // 除法
    assert_same::<<N6 as Divide<N2>>::Output, N3>();
}

fn main() {
    check();
}
