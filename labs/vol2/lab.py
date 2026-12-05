"""Small deterministic study models, not a production random source."""
from itertools import product
import sys


def lcg_period(a, c, modulus, seed):
    assert modulus > 0 and 0 <= seed < modulus
    seen = {}
    while seed not in seen:
        seen[seed] = len(seen)
        seed = (a * seed + c) % modulus
    return len(seen) - seen[seed]


def residue_counts(source_size, bound, reject):
    assert 0 < bound <= source_size
    limit = source_size - source_size % bound if reject else source_size
    counts = [0] * bound
    for raw in range(limit):
        counts[raw % bound] += 1
    return counts


def permutations_from_paths(size):
    out = set()
    for path in product(*(range(i + 1) for i in range(size - 1, 0, -1))):
        values = list(range(size))
        for i, j in zip(range(size - 1, 0, -1), path, strict=True):
            values[i], values[j] = values[j], values[i]
        out.add(tuple(values))
    return out


def limbs(value, radix):
    assert value >= 0 and radix >= 2
    out = []
    while value:
        value, digit = divmod(value, radix)
        out.append(digit)
    return out or [0]


def mul(a, b, radix):
    assert radix >= 2 and all(0 <= x < radix for x in (*a, *b))
    out = [0] * max(1, len(a) + len(b))
    for i, x in enumerate(a):
        carry = 0
        for j, y in enumerate(b):
            carry, out[i + j] = divmod(out[i + j] + x * y + carry, radix)
        out[i + len(b)] = carry
    while len(out) > 1 and out[-1] == 0:
        out.pop()
    return out


def egcd(a, b):
    assert a >= 0 and b >= 0
    x, y, z, w = 1, 0, 0, 1
    while b:
        q, r = divmod(a, b)
        a, b = b, r
        x, y, z, w = z, w, x - q * z, y - q * w
    return a, x, y


def horner(coeffs, x):
    out = 0
    for c in reversed(coeffs):
        out = out * x + c
    return out


def truncated_mul(a, b, n, m):
    out = [0] * n
    for i, x in enumerate(a[:n]):
        for j, y in enumerate(b[:n-i]):
            out[i+j] = (out[i+j] + x*y) % m
    return out


def unit_series_inverse(a, n, m):
    """Multiplicative inverse modulo x**n for a[0] == 1 modulo m."""
    assert n >= 0 and m >= 2 and a and a[0] % m == 1
    if n == 0:
        return []
    g = [1]
    while len(g) < n:
        k = min(n, 2*len(g))
        residue = [(-x) % m for x in truncated_mul(a, g, k, m)]
        residue[0] = (2 + residue[0]) % m
        g = truncated_mul(g, residue, k, m)
    return g


def demo(section):
    if section == 'random':
        print('lcg-period', lcg_period(5,1,16,0))
        print('residues', *residue_counts(16,6,False))
        print('rejected-map', *residue_counts(16,6,True))
        print('shuffle-paths', len(permutations_from_paths(3)))
    elif section == 'arithmetic':
        print('limbs', *mul(limbs(1234,100),limbs(5678,100),100))
        print('bezout', *egcd(84,30))
        print('horner', horner([5,-1,0,2],3))
        print('series', *unit_series_inverse([1,4],4,5))
    else:
        raise ValueError('choose random or arithmetic')


if __name__ == '__main__':
    for section in sys.argv[1:] or ['random','arithmetic']:
        demo(section)
