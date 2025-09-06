/// Alice's comprehensive test suite for Bob's mathematical functions
/// These tests will verify that Bob's implementation is correct

extern crate math_functions;

fn main() {
    println!("🧪 Running Alice's test suite for Bob's math functions...");
    
    let mut total_tests = 0;
    let mut passed_tests = 0;
    
    // Test factorial function
    println!("\n📊 Testing factorial function:");
    total_tests += test_factorial(&mut passed_tests);
    
    // Test fibonacci function
    println!("\n🔢 Testing fibonacci function:");
    total_tests += test_fibonacci(&mut passed_tests);
    
    // Test is_prime function
    println!("\n🔍 Testing is_prime function:");
    total_tests += test_is_prime(&mut passed_tests);
    
    // Test gcd function
    println!("\n🔄 Testing gcd function:");
    total_tests += test_gcd(&mut passed_tests);
    
    // Test sum_of_digits function
    println!("\n➕ Testing sum_of_digits function:");
    total_tests += test_sum_of_digits(&mut passed_tests);
    
    // Print final results
    println!("\n{}", "=".repeat(50));
    println!("📈 Test Results Summary:");
    println!("   Total tests: {}", total_tests);
    println!("   Passed: {}", passed_tests);
    println!("   Failed: {}", total_tests - passed_tests);
    println!("   Success rate: {:.1}%", (passed_tests as f64 / total_tests as f64) * 100.0);
    
    if passed_tests == total_tests {
        println!("✅ All tests passed! Bob's solution is correct.");
        std::process::exit(0);
    } else {
        println!("❌ Some tests failed! Bob's solution needs fixes.");
        std::process::exit(1);
    }
}

fn test_factorial(passed: &mut i32) -> i32 {
    let test_cases = vec![
        (0, 1),
        (1, 1),
        (5, 120),
        (10, 3628800),
        (12, 479001600),
    ];
    
    let mut tests = 0;
    for (input, expected) in test_cases {
        tests += 1;
        let result = math_functions::factorial(input);
        if result == expected {
            println!("   ✅ factorial({}) = {} (expected {})", input, result, expected);
            *passed += 1;
        } else {
            println!("   ❌ factorial({}) = {} (expected {})", input, result, expected);
        }
    }
    tests
}

fn test_fibonacci(passed: &mut i32) -> i32 {
    let test_cases = vec![
        (0, 0),
        (1, 1),
        (5, 5),
        (10, 55),
        (15, 610),
        (20, 6765),
    ];
    
    let mut tests = 0;
    for (input, expected) in test_cases {
        tests += 1;
        let result = math_functions::fibonacci(input);
        if result == expected {
            println!("   ✅ fibonacci({}) = {} (expected {})", input, result, expected);
            *passed += 1;
        } else {
            println!("   ❌ fibonacci({}) = {} (expected {})", input, result, expected);
        }
    }
    tests
}

fn test_is_prime(passed: &mut i32) -> i32 {
    let test_cases = vec![
        (0, false),
        (1, false),
        (2, true),
        (3, true),
        (4, false),
        (17, true),
        (25, false),
        (97, true),
        (100, false),
        (101, true),
    ];
    
    let mut tests = 0;
    for (input, expected) in test_cases {
        tests += 1;
        let result = math_functions::is_prime(input);
        if result == expected {
            println!("   ✅ is_prime({}) = {} (expected {})", input, result, expected);
            *passed += 1;
        } else {
            println!("   ❌ is_prime({}) = {} (expected {})", input, result, expected);
        }
    }
    tests
}

fn test_gcd(passed: &mut i32) -> i32 {
    let test_cases = vec![
        (48, 18, 6),
        (54, 24, 6),
        (17, 13, 1),
        (100, 75, 25),
        (12, 8, 4),
        (21, 14, 7),
    ];
    
    let mut tests = 0;
    for (a, b, expected) in test_cases {
        tests += 1;
        let result = math_functions::gcd(a, b);
        if result == expected {
            println!("   ✅ gcd({}, {}) = {} (expected {})", a, b, result, expected);
            *passed += 1;
        } else {
            println!("   ❌ gcd({}, {}) = {} (expected {})", a, b, result, expected);
        }
    }
    tests
}

fn test_sum_of_digits(passed: &mut i32) -> i32 {
    let test_cases = vec![
        (0, 0),
        (9, 9),
        (123, 6),
        (456, 15),
        (9876, 30),
        (12345, 15),
    ];
    
    let mut tests = 0;
    for (input, expected) in test_cases {
        tests += 1;
        let result = math_functions::sum_of_digits(input);
        if result == expected {
            println!("   ✅ sum_of_digits({}) = {} (expected {})", input, result, expected);
            *passed += 1;
        } else {
            println!("   ❌ sum_of_digits({}) = {} (expected {})", input, result, expected);
        }
    }
    tests
}
