# Rust Test Cases - Alice

Alice's comprehensive test suite for mathematical functions.

## Overview

This test suite validates Bob's implementation of various mathematical functions:

- ✅ Factorial calculations
- ✅ Fibonacci sequence generation
- ✅ Prime number detection  
- ✅ Greatest Common Divisor (GCD)
- ✅ Sum of digits calculation

## Running the Tests

```bash
# Build and run all tests
cargo run

# Alternative: Run as tests
cargo test
```

## Test Structure

The test runner executes comprehensive test cases for each function:

- **Factorial**: Tests edge cases (0!, 1!) and various values up to 12!
- **Fibonacci**: Tests sequence from F(0) to F(20)
- **Prime Detection**: Tests small numbers, edge cases, and larger primes
- **GCD**: Tests various number pairs including coprime numbers
- **Sum of Digits**: Tests single digits, multi-digit numbers, and edge cases

## Expected Output

```
🧪 Running Alice's test suite for Bob's math functions...

📊 Testing factorial function:
   ✅ factorial(0) = 1 (expected 1)
   ✅ factorial(1) = 1 (expected 1)
   ...

==================================================
📈 Test Results Summary:
   Total tests: 29
   Passed: 29
   Failed: 0
   Success rate: 100.0%
✅ All tests passed! Bob's solution is correct.
```

## Integration with git-app

This test suite is designed to work with the git-app multi-language test execution system:

1. Alice commits her test cases to this repository
2. Bob commits his solution to the solution repository
3. The git-app executes the tests against Bob's solution
4. Results are submitted to alkahest oracles for validation
