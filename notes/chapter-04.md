# Searching and sorting analysis

## Learning objective

Relate comparison counts to information.

## Concept and reasoning

A deterministic comparison sort on n distinct items must distinguish n! possible input orders. A binary decision tree of depth d has at most 2^d leaves, so some path has depth at least ceil(log2(n!)). Counting and radix approaches escape this bound by using additional operations on keys, not by violating it.

## Why this exists, when to use it, and alternatives

Use comparison sorting for arbitrary ordered objects; use noncomparison algorithms when bounded integer keys justify extra space or passes. Count worst-case and average-case costs separately.

## Original worked code example

~~~python
def insertion(a):
    a=list(a); comparisons=0
    for i in range(1,len(a)):
        j=i
        while j>0:
            comparisons+=1
            if a[j-1]<=a[j]: break
            a[j-1],a[j]=a[j],a[j-1]; j-=1
    return a,comparisons
assert insertion([4,3,2,1])==([1,2,3,4],6)
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** How many comparisons for reverse-sorted n elements in this algorithm?

**Answer:** 1+2+...+(n-1)=n(n-1)/2.

## Further reading

[Book reference and table of contents](https://cs.stanford.edu/~knuth/taocp.html).
