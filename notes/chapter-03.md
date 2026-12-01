# Randomness and sampling

## Learning objective

Connect a random generator's contract to an algorithm's distribution.

## Concept and reasoning

Uniform random integers can select a random permutation by choosing one of the remaining positions each step. If selection is unbiased, every sequence of choices has probability 1/n!, and corresponds to a unique permutation. A pseudorandom generator is deterministic given its seed; statistical suitability and cryptographic security are different criteria.

## Why this exists, when to use it, and alternatives

Use seeded random generators for reproducible simulations. Use a cryptographic generator for secrets. Avoid naive modulo reduction of a random range when its size is not divisible by the target range.

## Original worked code example

~~~python
import random
def shuffle(a,seed):
    a=list(a); r=random.Random(seed)
    for i in range(len(a)-1,0,-1):
        j=r.randrange(i+1)
        a[i],a[j]=a[j],a[i]
    return a
assert sorted(shuffle([1,2,3,4],7))==[1,2,3,4]
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why isn't a permutation-preservation test enough to prove uniformity?

**Answer:** Even an algorithm that never shuffles preserves all values; distributional correctness needs a probability argument.

## Further reading

[Book reference and table of contents](https://cs.stanford.edu/~knuth/taocp.html).
