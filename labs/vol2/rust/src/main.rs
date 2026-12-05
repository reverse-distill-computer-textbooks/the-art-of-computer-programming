use std::collections::BTreeSet;

fn lcg_period(a: u32, c: u32, m: u32, mut seed: u32) -> usize {
    let mut seen = vec![None; m as usize];
    let mut index = 0_usize;
    loop {
        if let Some(first) = seen[seed as usize] {
            return index - first;
        }
        seen[seed as usize] = Some(index);
        index += 1;
        seed = ((u64::from(a) * u64::from(seed) + u64::from(c)) % u64::from(m)) as u32;
    }
}

fn residue_counts(m: usize, bound: usize, reject: bool) -> Vec<usize> {
    assert!(0 < bound && bound <= m);
    let limit = if reject { m - m % bound } else { m };
    let mut count = vec![0; bound];
    for raw in 0..limit {
        count[raw % bound] += 1;
    }
    count
}

fn permutations(size: usize) -> BTreeSet<Vec<usize>> {
    fn collect(i: usize, row: &mut [usize], out: &mut BTreeSet<Vec<usize>>) {
        if i <= 1 {
            out.insert(row.to_vec());
            return;
        }
        for j in 0..i {
            row.swap(i - 1, j);
            collect(i - 1, row, out);
            row.swap(i - 1, j);
        }
    }
    let mut out = BTreeSet::new();
    collect(size, &mut (0..size).collect::<Vec<_>>(), &mut out);
    out
}

fn limbs(mut x: u128, base: u32) -> Vec<u32> {
    let base = u128::from(base);
    let mut out = Vec::new();
    loop {
        out.push((x % base) as u32);
        x /= base;
        if x == 0 {
            return out;
        }
    }
}

fn mul(a: &[u32], b: &[u32], base: u32) -> Vec<u32> {
    assert!(base >= 2 && a.iter().chain(b).all(|&x| x < base));
    let mut out = vec![0; (a.len() + b.len()).max(1)];
    let base = u64::from(base);
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0;
        for (j, &y) in b.iter().enumerate() {
            let t = u64::from(out[i + j]) + u64::from(x) * u64::from(y) + carry;
            out[i + j] = (t % base) as u32;
            carry = t / base;
        }
        out[i + b.len()] = carry as u32;
    }
    while out.len() > 1 && out.last() == Some(&0) {
        out.pop();
    }
    out
}

fn egcd(mut a: i64, mut b: i64) -> [i64; 3] {
    assert!(a >= 0 && b >= 0);
    let (mut x, mut y, mut z, mut w) = (1, 0, 0, 1);
    while b != 0 {
        let q = a / b;
        (a, b) = (b, a % b);
        (x, y, z, w) = (z, w, x - q * z, y - q * w);
    }
    [a, x, y]
}

fn horner(coeffs: &[i64], x: i64) -> i64 {
    coeffs.iter().rev().fold(0, |a, &c| a * x + c)
}

fn trunc(a: &[u32], b: &[u32], n: usize, m: u32) -> Vec<u32> {
    let mut out = vec![0; n];
    for (i, &x) in a.iter().take(n).enumerate() {
        for (j, &y) in b.iter().take(n - i).enumerate() {
            out[i + j] =
                ((u64::from(out[i + j]) + u64::from(x) * u64::from(y)) % u64::from(m)) as u32;
        }
    }
    out
}

fn inverse(a: &[u32], n: usize, m: u32) -> Vec<u32> {
    assert!(m >= 2 && !a.is_empty() && a[0] % m == 1);
    if n == 0 {
        return Vec::new();
    }
    let mut g = vec![1];
    while g.len() < n {
        let k = n.min(2 * g.len());
        let mut correction = trunc(a, &g, k, m);
        for x in &mut correction {
            *x = (m - *x) % m;
        }
        correction[0] = ((u64::from(correction[0]) + 2) % u64::from(m)) as u32;
        g = trunc(&g, &correction, k, m);
    }
    g
}

fn line<T: ToString>(name: &str, row: impl IntoIterator<Item = T>) {
    println!(
        "{name} {}",
        row.into_iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
}

fn demo(section: &str) {
    match section {
        "random" => {
            line("lcg-period", [lcg_period(5, 1, 16, 0)]);
            line("residues", residue_counts(16, 6, false));
            line("rejected-map", residue_counts(16, 6, true));
            line("shuffle-paths", [permutations(3).len()]);
        }
        "arithmetic" => {
            line("limbs", mul(&limbs(1234, 100), &limbs(5678, 100), 100));
            line("bezout", egcd(84, 30));
            line("horner", [horner(&[5, -1, 0, 2], 3)]);
            line("series", inverse(&[1, 4], 4, 5));
        }
        _ => panic!("choose random or arithmetic"),
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() {
        for section in ["random", "arithmetic"] {
            demo(section);
        }
    } else {
        for section in args {
            demo(&section);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_mapping_and_period() {
        assert_eq!(lcg_period(5, 1, 16, 0), 16);
        assert_eq!(lcg_period(2, 0, 16, 1), 1);
        assert_eq!(residue_counts(16, 6, false), [3, 3, 3, 3, 2, 2]);
        for m in 1..64 {
            for k in 1..=m {
                assert_eq!(residue_counts(m, k, true), vec![m / k; k]);
            }
        }
        assert_eq!(permutations(0).len(), 1);
        assert_eq!(permutations(4).len(), 24);
    }

    #[test]
    fn limb_product_matches_native_on_small_inputs() {
        for base in [2, 3, 10, 100, 65_536, u32::MAX] {
            for a in [0_u128, 1, 81, 100, 9999, 4_294_967_294] {
                for b in [0_u128, 1, 10, 989, 4_294_967_294] {
                    assert_eq!(
                        mul(&limbs(a, base), &limbs(b, base), base),
                        limbs(a * b, base)
                    );
                }
            }
        }
    }

    #[test]
    fn numerical_identities() {
        for a in 0..32 {
            for b in 0..32 {
                let [g, x, y] = egcd(a, b);
                assert_eq!(g, x * a + y * b);
                if g != 0 {
                    assert_eq!((a % g, b % g), (0, 0));
                }
            }
        }
        let a = [1, 4, 2, 7, 9];
        for n in 1..17 {
            let mut expected = vec![0; n];
            expected[0] = 1;
            assert_eq!(trunc(&a, &inverse(&a, n, 13), n, 13), expected);
        }
        assert_eq!(horner(&[5, -1, 0, 2], 3), 56);
    }
}
