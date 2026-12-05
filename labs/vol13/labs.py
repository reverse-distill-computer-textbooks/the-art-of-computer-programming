"""Independent TAOCP Volumes 1 and 3 teaching labs (chapters 1, 2, 5, 6)."""
import sys


def gcd_trace(a, b):
    assert a >= 0 and b >= 0
    steps = []
    while b:
        a, b = b, a % b
        steps.append((a, b))
    return a, steps


def inorder(nodes, index):
    stack, out = [], []
    while stack or index is not None:
        while index is not None:
            stack.append(index)
            index = nodes[index][1]
        index = stack.pop()
        value, _, index = nodes[index]
        out.append(value)
    return out


def inv_count(xs):
    """Count during a merge by charging each remaining left item."""
    if len(xs) < 2:
        return list(xs), 0
    mid = len(xs) // 2
    left, a = inv_count(xs[:mid])
    right, b = inv_count(xs[mid:])
    i = j = 0
    out = []
    count = a+b
    while i < len(left) and j < len(right):
        if left[i] <= right[j]:
            out.append(left[i])
            i += 1
        else:
            out.append(right[j])
            j += 1
            count += len(left)-i
    return out + left[i:] + right[j:], count


def stable_merge(left, right):
    i = j = 0
    out = []
    while i < len(left) and j < len(right):
        if left[i][0] <= right[j][0]:
            out.append(left[i])
            i += 1
        else:
            out.append(right[j])
            j += 1
    return out + left[i:] + right[j:]


def lower_bound(xs, key):
    lo, hi = 0, len(xs)
    while lo < hi:
        m = lo + (hi-lo)//2
        if xs[m] < key:
            lo = m+1
        else:
            hi = m
    return lo


def intersection(left, right):
    """Both postings are sorted with unique IDs."""
    i = j = 0
    out = []
    while i < len(left) and j < len(right):
        if left[i] < right[j]:
            i += 1
        elif left[i] > right[j]:
            j += 1
        else:
            out.append(left[i])
            i += 1
            j += 1
    return out


def joined(xs):
    return " ".join(map(str, xs))


def demo(chapter):
    if chapter == 1:
        gcd, steps = gcd_trace(84, 30)
        return f"gcd={gcd}; remainders=" + joined(b for _, b in steps)
    if chapter == 2:
        nodes = [(4,1,4), (2,2,3), (1,None,None), (3,None,None), (6,None,None)]
        return "inorder=" + joined(inorder(nodes, 0))
    if chapter == 5:
        _, count = inv_count([4,1,3,2])
        tags = stable_merge([(1,"A"),(3,"B")],[(1,"C"),(2,"D")])
        return f"inversions={count}; stable tags=" + joined(t for _, t in tags)
    if chapter == 6:
        return f"bounds={joined(lower_bound([2,4,4,9], k) for k in (4,6))}; intersection=" + joined(intersection([2,5,9,13],[1,5,10,13]))
    raise ValueError("chapter must be 1, 2, 5 or 6")


if __name__ == "__main__":
    for n in (map(int, sys.argv[1:]) if len(sys.argv) > 1 else [1,2,5,6]):
        print(f"{n:02} {demo(n)}")
