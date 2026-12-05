"""Small teaching models for combinatorial generation and search."""

def gray(n):
    return [i ^ (i >> 1) for i in range(1 << n)]


def combinations(n, k):
    if not 0 <= k <= n:
        return []
    state = list(range(k))
    out = []
    while True:
        out.append(tuple(state))
        pivot = next((i for i in reversed(range(k)) if state[i] < n-k+i), None)
        if pivot is None:
            return out
        state[pivot] += 1
        for i in range(pivot+1, k):
            state[i] = state[i-1]+1


def exact_cover(columns, rows):
    """Positive bit masks contained within columns; returns row-index sets."""
    assert all(row > 0 and row & ~columns == 0 for row in rows)

    def search(uncovered, trail):
        if not uncovered:
            return [tuple(sorted(trail))]
        first = uncovered & -uncovered
        return [answer for i, row in enumerate(rows)
                if row & first and row & uncovered == row
                for answer in search(uncovered ^ row, trail + (i,))]

    return search(columns, ())


def sat(variables, clauses):
    """Literals are signed, 1-based; discard duplicate literals before scanning."""
    clauses = [tuple(dict.fromkeys(c)) for c in clauses]
    assert all(1 <= abs(l) <= variables for c in clauses for l in c)

    def search(state):
        while True:
            forced = None
            for clause in clauses:
                if any(state[abs(l)-1] == (l > 0) for l in clause):
                    continue
                pending = [l for l in clause if state[abs(l)-1] is None]
                if not pending:
                    return None
                if len(pending) == 1:
                    forced = pending[0]
                    break
            if forced is None:
                break
            state[abs(forced)-1] = forced > 0
        if None not in state:
            return state
        v = state.index(None)
        for value in (False, True):
            child = state.copy()
            child[v] = value
            model = search(child)
            if model is not None:
                return model
        return None

    return search([None]*variables)


def color_count(vertices, edges, colors):
    """Count labelled colorings with simple binary inequality propagation."""
    if any(u == v for u, v in edges):
        return 0

    def count(domains):
        while True:
            changed = False
            for u, v in edges:
                for a, b in ((u,v),(v,u)):
                    if len(domains[a]) == 1 and domains[a] <= domains[b]:
                        domains[b] -= domains[a]
                        changed = True
            if not all(domains):
                return 0
            if not changed:
                break
        candidates = [(len(d), i) for i,d in enumerate(domains) if len(d) > 1]
        if not candidates:
            return 1
        _, idx = min(candidates)
        total = 0
        for c in domains[idx]:
            child = [d.copy() for d in domains]
            child[idx] = {c}
            total += count(child)
        return total

    return count([set(range(colors)) for _ in range(vertices)])


if __name__ == "__main__":
    words = gray(4)
    assert all((a ^ b).bit_count() == 1 for a,b in zip(words, words[1:]))
    print("gray", len(set(words)))
    print("combinations", len(combinations(5,3)))
    print("exact-cover", len(exact_cover(15, [3,5,2,12,8])))
    clauses = [[1,2],[-1,3],[-2]]
    print("sat", "".join(str(int(v)) for v in sat(3,clauses)))
    assert sat(3,clauses+[[-3]]) is None
    print("unsat yes")
    edges = [(0,1),(1,2),(0,2)]
    print("colorings", color_count(3,edges,2),color_count(3,edges,3))
