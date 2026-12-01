# Algorithms as mathematical objects

## Learning objective

Distinguish termination, partial correctness and complexity.

## Concept and reasoning

An algorithm has defined inputs and outputs, effective steps and a termination argument. The Euclidean algorithm maintains gcd(a,b)=gcd(b,a mod b). The second argument decreases for positive b, establishing termination. A proof of correct output is incomplete if the algorithm might loop forever.

## Why this exists, when to use it, and alternatives

Use invariants for iterative algorithms and induction for recursive algorithms. Unlike testing, a proof can cover all legal inputs, although tests still help find implementation errors.

## Original worked code example

~~~python
def gcd(a,b):
    assert a>=0 and b>=0
    while b: a,b=b,a%b
    return a
assert gcd(84,30)==6
assert gcd(0,5)==5
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why is gcd(a,b)=gcd(b,a mod b)?

**Answer:** A number divides both a and b iff it divides both b and a-q*b for integer q.

## Further reading

[Book reference and table of contents](https://cs.stanford.edu/~knuth/taocp.html).
