# Representation and linked structures

## Learning objective

Study how layout changes algorithm behavior.

## Concept and reasoning

Arrays support constant-time index access but insertion may require moving elements. Linked records support insertion after a known node by changing references, while locating that node can cost linear time. A free list recycles unused records; index-based links can be preferable to pointers for serialization.

## Why this exists, when to use it, and alternatives

Use a linked representation when stable node identities and local insertion dominate. Contiguous arrays typically have better locality and less per-record metadata. Abstract operations must be interpreted on an explicit machine model.

## Original worked code example

~~~python
class Node:
    def __init__(self,value,next=None):
        self.value=value; self.next=next
def insert_after(node,value):
    node.next=Node(value,node.next)
a=Node(1,Node(3)); insert_after(a,2)
assert a.next.value==2 and a.next.next.value==3
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Is insertion into a linked list always O(1)?

**Answer:** Only when the insertion location is already known; finding it may be O(n).

## Further reading

[Book reference and table of contents](https://cs.stanford.edu/~knuth/taocp.html).
