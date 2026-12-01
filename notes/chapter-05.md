# Combinatorial search and pruning

## Learning objective

Distinguish enumeration from search for a feasible solution.

## Concept and reasoning

Backtracking constructs a partial candidate, checks constraints, and recursively extends feasible states. For n queens, columns and both diagonals must be unique. Pruning an inconsistent prefix is sound because extending it cannot repair an already conflicting pair. Exponential worst-case cost remains possible.

## Why this exists, when to use it, and alternatives

Use backtracking when constraints permit early rejection and you need witnesses or enumeration. Dynamic programming can reuse equivalent subproblems; SAT or constraint solvers may exploit stronger inference. Never prune without proving preservation of solutions.

## Original worked code example

~~~python
def queens(n):
    def visit(cols):
        r=len(cols)
        if r==n: return 1
        return sum(visit(cols+[c]) for c in range(n)
                   if all(c!=d and abs(c-d)!=r-i
                          for i,d in enumerate(cols)))
    return visit([])
assert queens(4)==2
assert queens(1)==1
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why can diagonal conflicts be checked with absolute differences?

**Answer:** Two squares share a diagonal exactly when absolute row and column differences are equal.

## Further reading

[Book reference and table of contents](https://cs.stanford.edu/~knuth/taocp.html).
