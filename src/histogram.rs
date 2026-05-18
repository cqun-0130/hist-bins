//! Fixed-width histogram construction and ASCII rendering.

/// A histogram over a half-open range, with the final bucket closed on top.
#[derive(Debug, Clone)]
pub struct Histogram {
    edges: Vec<f64>,
    counts: Vec<u64>,
    total: u64,
}

impl Histogram {
    /// Builds an empty histogram covering `min..max` with `bins` buckets.
    pub fn new(min: f64, max: f64, bins: usize) -> Option<Self> {
        if bins == 0 || !min.is_finite() || !max.is_finite() || min > max {
            return None;
        }
        let (lo, hi) = if (max - min).abs() < f64::EPSILON {
            (min - 0.5, max + 0.5)
        } else {
            (min, max)
        };
        let width = (hi - lo) / bins as f64;
        let edges = (0..=bins).map(|i| lo + width * i as f64).collect();
        Some(Self {
            edges,
            counts: vec![0; bins],
            total: 0,
        })
    }

    /// Builds a histogram from integer samples in a single pass.
    pub fn from_values(values: &[i64], bins: usize) -> Option<Self> {
        let min = *values.iter().min()? as f64;
        let max = *values.iter().max()? as f64;
        let mut hist = Self::new(min, max, bins)?;
        for &value in values {
            hist.add(value as f64);
        }
        Some(hist)
    }

    /// Records one sample; values outside the range clamp to the nearest bucket.
    pub fn add(&mut self, value: f64) {
        let index = self.index_for(value);
        self.counts[index] += 1;
        self.total += 1;
    }

    fn index_for(&self, value: f64) -> usize {
        let bins = self.counts.len();
        let lo = self.edges[0];
        let width = self.bin_width();
        if value <= lo || width <= 0.0 {
            return 0;
        }
        let raw = ((value - lo) / width).floor();
        if raw < 0.0 {
            0
        } else if raw as usize >= bins {
            bins - 1
        } else {
            raw as usize
        }
    }

    /// Width of a single bucket in sample units.
    pub fn bin_width(&self) -> f64 {
        if self.edges.len() < 2 {
            0.0
        } else {
            self.edges[1] - self.edges[0]
        }
    }

    pub fn edges(&self) -> &[f64] {
        &self.edges
    }

    pub fn counts(&self) -> &[u64] {
        &self.counts
    }

    pub fn total(&self) -> u64 {
        self.total
    }

    /// Renders one line per bucket, bars scaled to `width` characters.
    pub fn render(&self, width: usize) -> String {
        let width = width.max(1);
        let peak = self.counts.iter().copied().max().unwrap_or(0).max(1);
        let mut out = String::new();
        for (i, &count) in self.counts.iter().enumerate() {
            let lo = self.edges[i];
            let hi = self.edges[i + 1];
            let scaled = (count as f64 / peak as f64) * width as f64;
            let mut bar_len = scaled.round() as usize;
            if count > 0 && bar_len == 0 {
                bar_len = 1;
            }
            out.push_str(&format!("[{:>9.2}, {:>9.2}) {:>7} {}\n", lo, hi, count, "#".repeat(bar_len)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_input_still_bins() {
        let hist = Histogram::from_values(&[4, 4, 4], 3).unwrap();
        assert_eq!(hist.total(), 3);
        assert_eq!(hist.counts().to_vec(), vec![0, 3, 0]);
    }

    #[test]
    fn max_value_lands_in_last_bucket() {
        let hist = Histogram::from_values(&[0, 5, 10], 5).unwrap();
        assert_eq!(hist.counts()[4], 1);
        assert_eq!(hist.total(), 3);
    }

    #[test]
    fn zero_bins_is_rejected() {
        assert!(Histogram::new(0.0, 1.0, 0).is_none());
    }

    #[test]
    fn bars_never_exceed_width() {
        let hist = Histogram::from_values(&[1, 2, 3, 4, 5, 6], 3).unwrap();
        for line in hist.render(8).lines() {
            let bar = line.split_whitespace().last().unwrap_or("");
            assert!(bar.len() <= 8);
        }
    }
}
