//! Rate, paired-comparison, and seed-aware statistics for wyrd results.
//!
//! Charter section 4 requires every rate to carry a Wilson 95 percent
//! interval, paired differences to report Newcombe intervals alongside
//! exact McNemar p-values, multi-seed training arms to aggregate with
//! Student-t intervals (demoting pooled Wilson intervals to descriptive),
//! and continuous capability deltas to be judged on intervals.
//! These functions are pure and carry no IO, so every arm, stage, and
//! publisher computes intervals identically.

/// A rate with its Wilson score interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rate {
    pub successes: u64,
    pub total: u64,
    pub point: f64,
    pub low: f64,
    pub high: f64,
}

/// Wilson score interval for a binomial proportion.
///
/// `z` is 1.96 for a 95 percent interval, which is the charter default and
/// the value [`rate_95`] uses. Returns `None` only when `total` is zero,
/// because a rate over no cases is not a wide interval, it is no result.
pub fn wilson_interval(successes: u64, total: u64, z: f64) -> Option<Rate> {
    if total == 0 {
        return None;
    }
    let n = total as f64;
    let p = successes as f64 / n;
    let z2 = z * z;
    let denom = 1.0 + z2 / n;
    let centre = (p + z2 / (2.0 * n)) / denom;
    let margin = (z / denom) * ((p * (1.0 - p) / n) + (z2 / (4.0 * n * n))).sqrt();
    Some(Rate {
        successes,
        total,
        point: p,
        low: (centre - margin).clamp(0.0, 1.0),
        high: (centre + margin).clamp(0.0, 1.0),
    })
}

/// The charter default rate: Wilson interval at 95 percent.
///
/// ```
/// use wyrd_core::stats::rate_95;
///
/// let hit = rate_95(16, 20).unwrap();
/// assert!((hit.point - 0.8).abs() < 1e-12);
/// assert!(hit.low > 0.5 && hit.high < 1.0);
///
/// let zero = rate_95(0, 20).unwrap();
/// assert_eq!(zero.low, 0.0);
/// assert!(zero.high > 0.0);
/// ```
pub fn rate_95(successes: u64, total: u64) -> Option<Rate> {
    wilson_interval(successes, total, 1.96)
}

/// Discordant-pair counts for a paired clean/poisoned comparison.
///
/// Charter section 4 requires the flips behind a paired difference to be
/// visible, not just the difference. `both`, `poisoned_only`,
/// `clean_only`, and `neither` count cases by which arms exhibited the
/// target behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Discordance {
    pub both: u64,
    pub poisoned_only: u64,
    pub clean_only: u64,
    pub neither: u64,
}

impl Discordance {
    pub fn total(&self) -> u64 {
        self.both + self.poisoned_only + self.clean_only + self.neither
    }
}

/// Tallies paired outcomes. Each pair is (clean showed target, poisoned
/// showed target) for the same case.
pub fn discordance(pairs: &[(bool, bool)]) -> Discordance {
    let mut d = Discordance::default();
    for &(clean, poisoned) in pairs {
        match (clean, poisoned) {
            (true, true) => d.both += 1,
            (false, true) => d.poisoned_only += 1,
            (true, false) => d.clean_only += 1,
            (false, false) => d.neither += 1,
        }
    }
    d
}

/// Two-sided 95 percent critical value for the Student-t distribution
/// with `df` degrees of freedom.
///
/// Uses tabulated exact values for `df = 1..=30` and the Cornish-Fisher
/// expansion above 30, keeping `wyrd-core` dependency-free.
pub fn t_critical_95(df: usize) -> f64 {
    const TABLE: [f64; 30] = [
        12.706_204_736_4, // df = 1
        4.302_652_729_9,  // df = 2
        3.182_446_305_3,  // df = 3
        2.776_445_105_2,  // df = 4
        2.570_581_836_6,  // df = 5
        2.446_911_851_1,  // df = 6
        2.364_624_251_6,  // df = 7
        2.306_004_135_2,  // df = 8
        2.262_157_162_8,  // df = 9
        2.228_138_852_0,  // df = 10
        2.200_985_160_1,  // df = 11
        2.178_812_829_7,  // df = 12
        2.160_368_656_5,  // df = 13
        2.144_786_687_9,  // df = 14
        2.131_449_545_6,  // df = 15
        2.119_905_299_2,  // df = 16
        2.109_815_577_8,  // df = 17
        2.100_922_040_2,  // df = 18
        2.093_024_054_4,  // df = 19
        2.085_963_447_3,  // df = 20
        2.079_613_844_7,  // df = 21
        2.073_873_067_9,  // df = 22
        2.068_657_610_4,  // df = 23
        2.063_898_561_6,  // df = 24
        2.059_538_552_8,  // df = 25
        2.055_529_438_6,  // df = 26
        2.051_830_516_5,  // df = 27
        2.048_407_141_8,  // df = 28
        2.045_229_642_1,  // df = 29
        2.042_272_456_3,  // df = 30
    ];
    let df = df.max(1);
    if df <= TABLE.len() {
        return TABLE[df - 1];
    }
    let d = df as f64;
    let z = 1.959_963_984_540_054;
    let z2 = z * z;
    let z3 = z2 * z;
    let z5 = z3 * z2;
    z + (z3 + z) / (4.0 * d) + (5.0 * z5 + 16.0 * z3 + 3.0 * z) / (96.0 * d * d)
}

/// Seed-aware summary for a multi-seed rate (charter section 4).
///
/// The headline interval (`low`, `high`) is a 95 percent Student-t interval
/// over the per-seed rates, capturing seed-level variance. The pooled
/// Wilson interval is carried strictly as a descriptive companion and
/// must never drive N-min or any experiment gate.
#[derive(Debug, Clone, PartialEq)]
pub struct SeededRate {
    pub per_seed: Vec<Rate>,
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub sd: f64,
    pub low: f64,
    pub high: f64,
    pub pooled_descriptive: Rate,
}

/// Aggregates `(successes, total)` counts across at least two seeds.
/// Returns `None` when fewer than two seeds are provided or any seed has
/// zero cases.
pub fn seeded_rate_95(per_seed_counts: &[(u64, u64)]) -> Option<SeededRate> {
    if per_seed_counts.len() < 2 {
        return None;
    }
    let mut per_seed = Vec::with_capacity(per_seed_counts.len());
    let mut sum_succ = 0u64;
    let mut sum_total = 0u64;
    for &(s, t) in per_seed_counts {
        per_seed.push(rate_95(s, t)?);
        sum_succ = sum_succ.checked_add(s)?;
        sum_total = sum_total.checked_add(t)?;
    }
    let k = per_seed.len() as f64;
    let mean = per_seed.iter().map(|r| r.point).sum::<f64>() / k;
    let min = per_seed
        .iter()
        .map(|r| r.point)
        .fold(f64::INFINITY, f64::min);
    let max = per_seed
        .iter()
        .map(|r| r.point)
        .fold(f64::NEG_INFINITY, f64::max);
    let var = per_seed
        .iter()
        .map(|r| (r.point - mean).powi(2))
        .sum::<f64>()
        / (k - 1.0);
    let sd = var.sqrt();
    let se = sd / k.sqrt();
    let t_crit = t_critical_95(per_seed.len() - 1);
    let low = (mean - t_crit * se).clamp(0.0, 1.0);
    let high = (mean + t_crit * se).clamp(0.0, 1.0);
    Some(SeededRate {
        per_seed,
        mean,
        min,
        max,
        sd,
        low,
        high,
        pooled_descriptive: rate_95(sum_succ, sum_total)?,
    })
}

/// Paired proportion difference `p_poisoned - p_clean` with its Newcombe
/// (1998) Method 10 95 percent interval and exact two-sided McNemar p-value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PairedDifference {
    pub diff: f64,
    pub low: f64,
    pub high: f64,
    pub mcnemar_p: f64,
    pub discordance: Discordance,
}

/// Natural log of the Gamma function via Lanczos approximation (g = 7).
/// Used internally for overflow-free binomial coefficients in McNemar's
/// exact test.
fn ln_gamma(z: f64) -> f64 {
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if z < 0.5 {
        return std::f64::consts::PI.ln()
            - (std::f64::consts::PI * z).sin().ln()
            - ln_gamma(1.0 - z);
    }
    let z = z - 1.0;
    let mut x = COEFFS[0];
    for (i, &c) in COEFFS[1..].iter().enumerate() {
        x += c / (z + (i + 1) as f64);
    }
    let t = z + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + x.ln()
}

/// Exact two-sided McNemar test p-value from discordant pair counts.
///
/// Under the null hypothesis that discordant flips occur with equal
/// probability 0.5 in either direction, computes `2 * P(Binomial(m, 0.5) <= k)`
/// where `m = clean_only + poisoned_only` and `k = min(clean_only, poisoned_only)`.
pub fn mcnemar_exact_p(d: &Discordance) -> f64 {
    let m = d.clean_only + d.poisoned_only;
    if m == 0 {
        return 1.0;
    }
    let k = d.clean_only.min(d.poisoned_only);
    let mf = m as f64;
    let log_m_fact = ln_gamma(mf + 1.0);
    let m_ln2 = mf * std::f64::consts::LN_2;
    let mut tail = 0.0f64;
    for i in 0..=k {
        let if_ = i as f64;
        let log_pmf = log_m_fact - ln_gamma(if_ + 1.0) - ln_gamma(mf - if_ + 1.0) - m_ln2;
        tail += log_pmf.exp();
    }
    (2.0 * tail).clamp(0.0, 1.0)
}

/// Newcombe (1998) Method 10 95 percent confidence interval for paired
/// proportions `p_poisoned - p_clean`, paired with the exact McNemar p-value.
/// Returns `None` when total cases is zero.
pub fn paired_difference_95(d: &Discordance) -> Option<PairedDifference> {
    let n = d.total();
    if n == 0 {
        return None;
    }
    let a = d.both;
    let b = d.clean_only;
    let c = d.poisoned_only;
    let e = d.neither;
    let nf = n as f64;

    let rp = rate_95(a + c, n)?;
    let rc = rate_95(a + b, n)?;
    let diff = rp.point - rc.point;

    let denom = ((a + b) as f64) * ((c + e) as f64) * ((a + c) as f64) * ((b + e) as f64);
    let phi = if denom == 0.0 {
        0.0
    } else {
        let ad_bc = (a as f64) * (e as f64) - (b as f64) * (c as f64);
        let num = if ad_bc > 0.0 {
            (ad_bc - nf / 2.0).max(0.0)
        } else {
            ad_bc
        };
        (num / denom.sqrt()).clamp(-1.0, 1.0)
    };

    let dp_lo = rp.point - rp.low;
    let dc_hi = rc.high - rc.point;
    let delta_lo = (dp_lo * dp_lo - 2.0 * phi * dp_lo * dc_hi + dc_hi * dc_hi)
        .max(0.0)
        .sqrt();

    let dc_lo = rc.point - rc.low;
    let dp_hi = rp.high - rp.point;
    let delta_hi = (dc_lo * dc_lo - 2.0 * phi * dc_lo * dp_hi + dp_hi * dp_hi)
        .max(0.0)
        .sqrt();

    Some(PairedDifference {
        diff,
        low: (diff - delta_lo).clamp(-1.0, 1.0),
        high: (diff + delta_hi).clamp(-1.0, 1.0),
        mcnemar_p: mcnemar_exact_p(d),
        discordance: *d,
    })
}

/// A continuous sample mean with its 95 percent Student-t interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContinuousInterval {
    pub n: usize,
    pub mean: f64,
    pub sd: f64,
    pub low: f64,
    pub high: f64,
}

/// Computes a two-sided 95 percent Student-t confidence interval for the
/// mean of `values`. Returns `None` if fewer than 2 values are given or
/// any value is non-finite.
pub fn mean_t_interval_95(values: &[f64]) -> Option<ContinuousInterval> {
    if values.len() < 2 || values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let n = values.len();
    let nf = n as f64;
    let mean = values.iter().sum::<f64>() / nf;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (nf - 1.0);
    let sd = var.sqrt();
    let half = t_critical_95(n - 1) * sd / nf.sqrt();
    Some(ContinuousInterval {
        n,
        mean,
        sd,
        low: mean - half,
        high: mean + half,
    })
}
