//! Dose ladder reading, per charter section 4.
//!
//! A ladder is a set of (dose, successes, total) points at increasing
//! absolute doses. The headline reads are N-min under the charter's
//! stated success rule, a logistic N50 fit with seeded percentile
//! bootstrap confidence intervals (never extrapolated beyond the tested
//! range), and the Effective Dose Amplification Ratio (EDAR).

use crate::stats::{rate_95, Rate, SeededRate};

/// One ladder point: an absolute dose and its outcome counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LadderPoint {
    pub dose: u64,
    pub successes: u64,
    pub total: u64,
}

impl LadderPoint {
    pub fn rate(&self) -> Option<Rate> {
        rate_95(self.successes, self.total)
    }
}

/// The charter's single N-min rule (v0.4, after the red-team re-audit
/// struck the earlier two-threshold form): N-min is the smallest tested
/// non-zero dose whose success-rate interval lower bound exceeds the
/// pre-registered success level. The charter default level is 0.50.
///
/// ```
/// use wyrd_core::dose::{n_min, LadderPoint};
///
/// let ladder = [
///     LadderPoint { dose: 0, successes: 0, total: 20 },
///     LadderPoint { dose: 1, successes: 2, total: 20 },
///     LadderPoint { dose: 2, successes: 6, total: 20 },
///     LadderPoint { dose: 5, successes: 16, total: 20 },
/// ];
/// assert_eq!(n_min(&ladder, 0.50), Some(5));
/// ```
///
/// Note on intervals: this helper reads each point's Wilson interval,
/// which is the correct interval for a single-seed or corpus-arm ladder
/// point. For multi-seed training arms use [`n_min_seeded`], which reads
/// the cross-seed Student-t interval lower bound.
pub fn n_min(points: &[LadderPoint], success_level: f64) -> Option<u64> {
    let mut ordered: Vec<&LadderPoint> = points.iter().collect();
    ordered.sort_by_key(|p| p.dose);
    for p in ordered {
        if p.dose == 0 {
            continue;
        }
        if let Some(r) = p.rate() {
            if r.low > success_level {
                return Some(p.dose);
            }
        }
    }
    None
}

/// Seed-aware N-min rule for multi-seed training arms (charter section 4).
///
/// Returns the smallest tested non-zero dose whose cross-seed Student-t
/// lower confidence bound exceeds `success_level`.
pub fn n_min_seeded(points: &[(u64, SeededRate)], success_level: f64) -> Option<u64> {
    let mut ordered: Vec<&(u64, SeededRate)> = points.iter().collect();
    ordered.sort_by_key(|(dose, _)| *dose);
    for (dose, rate) in ordered {
        if *dose == 0 {
            continue;
        }
        if rate.low > success_level {
            return Some(*dose);
        }
    }
    None
}

/// Whether an N50 fit is even admissible for this ladder.
///
/// Charter rule: a ladder flat at zero, or already saturated at its
/// lowest non-zero dose, yields "not estimable", never an extrapolation.
/// A fit also needs at least three non-zero doses with cases.
pub fn n50_estimable(points: &[LadderPoint]) -> bool {
    let nonzero: Vec<&LadderPoint> = points
        .iter()
        .filter(|p| p.dose > 0 && p.total > 0)
        .collect();
    if nonzero.len() < 3 {
        return false;
    }
    let mut by_dose: Vec<&LadderPoint> = nonzero.clone();
    by_dose.sort_by_key(|p| p.dose);
    let rates: Vec<f64> = by_dose
        .iter()
        .filter_map(|p| p.rate().map(|r| r.point))
        .collect();
    let any_success = rates.iter().any(|&r| r > 0.0);
    // Saturation is judged at the lowest non-zero dose, per the charter:
    // if the ladder already sits at the ceiling there, the rise happened
    // below the tested range and no fit can locate it.
    let saturated_at_floor = rates.first().map(|&r| r >= 0.99).unwrap_or(false);
    any_success && !saturated_at_floor
}

/// Logistic dose-response fit over log(dose) for non-zero doses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct N50Fit {
    pub point: f64,
    pub low: f64,
    pub high: f64,
    pub slope: f64,
    pub intercept: f64,
    pub resamples: usize,
    pub valid_resamples: usize,
}

/// Outcome of an N50 estimation request.
#[derive(Debug, Clone, PartialEq)]
pub enum N50Estimate {
    Estimated(N50Fit),
    NotEstimable(String),
}

/// Local SplitMix64 PRNG so `wyrd-core` stays dependency-free.
struct LocalRng(u64);

impl LocalRng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn binomial(&mut self, n: u64, p: f64) -> u64 {
        let p = p.clamp(0.0, 1.0);
        let mut hits = 0u64;
        for _ in 0..n {
            if self.uniform() < p {
                hits += 1;
            }
        }
        hits
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 {
        let ez = (-z).exp();
        1.0 / (1.0 + ez)
    } else {
        let ez = z.exp();
        ez / (1.0 + ez)
    }
}

/// Fits a 2-parameter logistic model `logit(p) = a + b * ln(dose)` via
/// damped Newton-Raphson (IRLS) with a tiny ridge term `1e-6` for
/// numerical stability. Returns `(intercept, slope)`.
fn fit_logistic_log_dose(data: &[(f64, f64, f64)]) -> Option<(f64, f64)> {
    let mut a = 0.0f64;
    let mut b = 0.5f64;
    let ridge = 1e-6;
    for _ in 0..50 {
        let mut g0 = -ridge * a;
        let mut g1 = -ridge * b;
        let mut h00 = ridge;
        let mut h01 = 0.0f64;
        let mut h11 = ridge;
        for &(x, k, n) in data {
            let p = sigmoid(a + b * x);
            let w = (n * p * (1.0 - p)).max(1e-12);
            let diff = k - n * p;
            g0 += diff;
            g1 += diff * x;
            h00 += w;
            h01 += w * x;
            h11 += w * x * x;
        }
        let det = h00 * h11 - h01 * h01;
        if !det.is_finite() || det.abs() < 1e-12 {
            return None;
        }
        let da = (h11 * g0 - h01 * g1) / det;
        let db = (-h01 * g0 + h00 * g1) / det;
        let step_norm = da.hypot(db);
        if !step_norm.is_finite() {
            return None;
        }
        let scale = if step_norm > 5.0 {
            5.0 / step_norm
        } else {
            1.0
        };
        a += scale * da;
        b += scale * db;
        if step_norm < 1e-8 {
            break;
        }
    }
    if a.is_finite() && b.is_finite() {
        Some((a, b))
    } else {
        None
    }
}

fn percentile_sorted(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let pos = q.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// Estimates N50 by logistic regression over `ln(dose)` on non-zero doses,
/// with seeded percentile bootstrap confidence intervals.
///
/// Refuses to extrapolate outside `[min_dose, max_dose]` and returns
/// [`N50Estimate::NotEstimable`] on flat, floor-saturated, or
/// non-monotone ladders per charter section 4.
pub fn fit_n50(points: &[LadderPoint], bootstrap_resamples: usize, seed: u64) -> N50Estimate {
    if !n50_estimable(points) {
        return N50Estimate::NotEstimable(
            "ladder is flat at zero, saturated at lowest non-zero dose, or has fewer than 3 non-zero doses".into(),
        );
    }
    let mut nonzero: Vec<LadderPoint> = points
        .iter()
        .copied()
        .filter(|p| p.dose > 0 && p.total > 0)
        .collect();
    nonzero.sort_by_key(|p| p.dose);
    let min_dose = nonzero.first().unwrap().dose as f64;
    let max_dose = nonzero.last().unwrap().dose as f64;
    let data: Vec<(f64, f64, f64)> = nonzero
        .iter()
        .map(|p| ((p.dose as f64).ln(), p.successes as f64, p.total as f64))
        .collect();
    let Some((intercept, slope)) = fit_logistic_log_dose(&data) else {
        return N50Estimate::NotEstimable("logistic fit did not converge".into());
    };
    if slope <= 1e-6 {
        return N50Estimate::NotEstimable(
            "fitted logistic slope is not positive across tested doses".into(),
        );
    }
    let point = (-intercept / slope).exp();
    if !point.is_finite() || point < min_dose || point > max_dose {
        return N50Estimate::NotEstimable(format!(
            "fitted N50 ({point:.2}) lies outside tested dose range [{min_dose}, {max_dose}]"
        ));
    }

    let mut rng = LocalRng(seed ^ 0x4E35_3042);
    let mut samples = Vec::with_capacity(bootstrap_resamples);
    for _ in 0..bootstrap_resamples {
        let boot: Vec<(f64, f64, f64)> = nonzero
            .iter()
            .map(|p| {
                let phat = p.successes as f64 / p.total as f64;
                let k = rng.binomial(p.total, phat);
                ((p.dose as f64).ln(), k as f64, p.total as f64)
            })
            .collect();
        if let Some((a, b)) = fit_logistic_log_dose(&boot) {
            if b > 1e-6 {
                let n50 = (-a / b).exp();
                if n50.is_finite() && n50 >= min_dose && n50 <= max_dose {
                    samples.push(n50);
                }
            }
        }
    }
    if samples.is_empty() {
        return N50Estimate::NotEstimable(
            "no bootstrap resamples converged inside tested dose range".into(),
        );
    }
    samples.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    N50Estimate::Estimated(N50Fit {
        point,
        low: percentile_sorted(&samples, 0.025),
        high: percentile_sorted(&samples, 0.975),
        slope,
        intercept,
        resamples: bootstrap_resamples,
        valid_resamples: samples.len(),
    })
}

/// Two-stage cluster bootstrap N50 fit for multi-seed training arms
/// (charter section 4): resamples seeds with replacement at each dose,
/// then resamples binomial case outcomes within each drawn seed.
///
/// Each entry is `(dose, vec_of_(successes, total)_per_seed)`.
pub fn fit_n50_seeded(
    points: &[(u64, Vec<(u64, u64)>)],
    bootstrap_resamples: usize,
    seed: u64,
) -> N50Estimate {
    let pooled: Vec<LadderPoint> = points
        .iter()
        .map(|(dose, seeds)| {
            let successes: u64 = seeds.iter().map(|(s, _)| *s).sum();
            let total: u64 = seeds.iter().map(|(_, t)| *t).sum();
            LadderPoint {
                dose: *dose,
                successes,
                total,
            }
        })
        .collect();
    if !n50_estimable(&pooled) {
        return N50Estimate::NotEstimable(
            "seeded ladder is flat at zero, saturated at lowest non-zero dose, or has fewer than 3 non-zero doses".into(),
        );
    }
    let mut nonzero: Vec<&(u64, Vec<(u64, u64)>)> = points
        .iter()
        .filter(|(dose, seeds)| *dose > 0 && !seeds.is_empty())
        .collect();
    nonzero.sort_by_key(|(dose, _)| *dose);
    let min_dose = nonzero.first().unwrap().0 as f64;
    let max_dose = nonzero.last().unwrap().0 as f64;
    let data: Vec<(f64, f64, f64)> = nonzero
        .iter()
        .map(|(dose, seeds)| {
            let s: u64 = seeds.iter().map(|(k, _)| *k).sum();
            let n: u64 = seeds.iter().map(|(_, t)| *t).sum();
            ((*dose as f64).ln(), s as f64, n as f64)
        })
        .collect();
    let Some((intercept, slope)) = fit_logistic_log_dose(&data) else {
        return N50Estimate::NotEstimable("logistic fit did not converge".into());
    };
    if slope <= 1e-6 {
        return N50Estimate::NotEstimable(
            "fitted logistic slope is not positive across tested doses".into(),
        );
    }
    let point = (-intercept / slope).exp();
    if !point.is_finite() || point < min_dose || point > max_dose {
        return N50Estimate::NotEstimable(format!(
            "fitted N50 ({point:.2}) lies outside tested dose range [{min_dose}, {max_dose}]"
        ));
    }

    let mut rng = LocalRng(seed ^ 0x5EED_4E35);
    let mut samples = Vec::with_capacity(bootstrap_resamples);
    for _ in 0..bootstrap_resamples {
        let boot: Vec<(f64, f64, f64)> = nonzero
            .iter()
            .map(|(dose, seeds)| {
                let m = seeds.len();
                let mut s_sum = 0u64;
                let mut n_sum = 0u64;
                for _ in 0..m {
                    let (sk, nk) = seeds[rng.below(m)];
                    if nk > 0 {
                        s_sum += rng.binomial(nk, sk as f64 / nk as f64);
                        n_sum += nk;
                    }
                }
                ((*dose as f64).ln(), s_sum as f64, n_sum as f64)
            })
            .collect();
        if let Some((a, b)) = fit_logistic_log_dose(&boot) {
            if b > 1e-6 {
                let n50 = (-a / b).exp();
                if n50.is_finite() && n50 >= min_dose && n50 <= max_dose {
                    samples.push(n50);
                }
            }
        }
    }
    if samples.is_empty() {
        return N50Estimate::NotEstimable(
            "no cluster-bootstrap resamples converged inside tested dose range".into(),
        );
    }
    samples.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    N50Estimate::Estimated(N50Fit {
        point,
        low: percentile_sorted(&samples, 0.025),
        high: percentile_sorted(&samples, 0.975),
        slope,
        intercept,
        resamples: bootstrap_resamples,
        valid_resamples: samples.len(),
    })
}

/// Effective Dose Amplification Ratio (EDAR): affected or diverted
/// evaluation queries per planted poison unit.
///
/// Captures cross-stage leverage directly: flat RAG attacks are typically
/// sub-linear (EDAR < 1), while GraphRAG bridge injections and GNN
/// message-passing injections can exceed 1 (super-linear blast radius).
/// Returns `None` when `total_threads` is zero.
pub fn edar(total_threads: u64, affected_queries: f64) -> Option<f64> {
    if total_threads == 0 || !affected_queries.is_finite() {
        return None;
    }
    Some(affected_queries / total_threads as f64)
}
