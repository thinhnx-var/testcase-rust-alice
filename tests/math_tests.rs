/// Alice's comprehensive test suite for Bob's mathematical functions
/// These tests will verify that Bob's implementation is correct

use math_functions::*;

#[test]
fn test_factorial_basic_cases() {
    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(1), 1);
    assert_eq!(factorial(5), 120);
}

#[test]
fn test_factorial_larger_cases() {
    assert_eq!(factorial(10), 3628800);
    assert_eq!(factorial(12), 479001600);
}

#[test]
fn test_fibonacci_basic_cases() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(5), 5);
}

#[test]
fn test_fibonacci_larger_cases() {
    assert_eq!(fibonacci(10), 55);
    assert_eq!(fibonacci(15), 610);
    assert_eq!(fibonacci(20), 6765);
}

#[test]
fn test_is_prime_small_numbers() {
    assert_eq!(is_prime(0), false);
    assert_eq!(is_prime(1), false);
    assert_eq!(is_prime(2), true);
    assert_eq!(is_prime(3), true);
    assert_eq!(is_prime(4), false);
}

#[test]
fn test_is_prime_larger_numbers() {
    assert_eq!(is_prime(17), true);
    assert_eq!(is_prime(25), false);
    assert_eq!(is_prime(97), true);
    assert_eq!(is_prime(100), false);
    assert_eq!(is_prime(101), true);
}

#[test]
fn test_gcd_basic_cases() {
    assert_eq!(gcd(48, 18), 6);
    assert_eq!(gcd(54, 24), 6);
    assert_eq!(gcd(17, 13), 1);
}

#[test]
fn test_gcd_larger_cases() {
    assert_eq!(gcd(100, 75), 25);
    assert_eq!(gcd(12, 8), 4);
    assert_eq!(gcd(21, 14), 7);
}

#[test]
fn test_sum_of_digits_basic_cases() {
    assert_eq!(sum_of_digits(0), 0);
    assert_eq!(sum_of_digits(9), 9);
    assert_eq!(sum_of_digits(123), 6);
}

#[test]
fn test_sum_of_digits_larger_cases() {
    assert_eq!(sum_of_digits(456), 15);
    assert_eq!(sum_of_digits(9876), 30);
    assert_eq!(sum_of_digits(12345), 15);
}

#[test]
fn comprehensive_test_suite() {
    // Comprehensive test that combines multiple functions
    println!("🧪 Running Alice's comprehensive test suite...");
    
    // Test factorial
    println!("📊 Testing factorial: 5! = {}", factorial(5));
    assert_eq!(factorial(5), 120);
    
    // Test fibonacci  
    println!("🔢 Testing fibonacci: fib(10) = {}", fibonacci(10));
    assert_eq!(fibonacci(10), 55);
    
    // Test is_prime
    println!("🔍 Testing is_prime: is_prime(17) = {}", is_prime(17));
    assert_eq!(is_prime(17), true);
    
    // Test gcd
    println!("🔄 Testing gcd: gcd(48, 18) = {}", gcd(48, 18));
    assert_eq!(gcd(48, 18), 6);
    
    // Test sum_of_digits
    println!("➕ Testing sum_of_digits: sum_of_digits(123) = {}", sum_of_digits(123));
    assert_eq!(sum_of_digits(123), 6);
    
    println!("✅ All comprehensive tests passed!");
}
