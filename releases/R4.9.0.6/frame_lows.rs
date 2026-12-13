// SPDX-License-Identifier: GPL-3.0-or-later
// frame_lows and its test from skuza-oss/vodka, crates/larp-gpu/src/overlay/perf.rs
// ad61e45734ef790fe2de3f16e425eb566e48fc2d (modified visibility). CSV adapter for Vice Knights.
/// Frame times (ms) for the 1% low, 0.1% low, and longest frame. Uses
/// `select_nth_unstable_by` for the mean duration of the slowest fraction.
fn frame_lows(times: impl ExactSizeIterator<Item = f32>) -> Option<[f32; 3]> {
    let count = times.len();
    if count < 100 {
        return None;
    }
    let mut samples: Vec<_> = times.collect();
    let one = count.div_ceil(100);
    let tenth = count.div_ceil(1000);
    let descending = |a: &f32, b: &f32| b.total_cmp(a);
    samples.select_nth_unstable_by(one - 1, descending);
    let tail = &mut samples[..one];
    tail.sort_unstable_by(descending);
    Some([
        tail.iter().sum::<f32>() / one as f32,
        tail[..tenth].iter().sum::<f32>() / tenth as f32,
        tail[0],
    ])
}

#[cfg(test)]
#[test]
fn frame_lows_match_the_sorted_tail_across_cutoffs_and_ties() {
    for n in [0usize, 99, 100, 101, 200, 999, 1000, 1001, 3600] {
        let mut times: Vec<_> = (0..n).map(|i| (i * 37 % 53 + 5) as f32).collect();
        let got = frame_lows(times.iter().copied());
        if n < 100 {
            assert_eq!(got, None);
            continue;
        }
        times.sort_by(|a, b| b.total_cmp(a));
        let mean = |k: usize| times[..k].iter().sum::<f32>() / k as f32;
        assert_eq!(got, Some([mean(n.div_ceil(100)), mean(n.div_ceil(1000)), times[0]]));
    }
}


fn main() -> Result<(),Box<dyn std::error::Error>> {
 let data=std::fs::read_to_string(std::env::args().nth(1).ok_or("missing input")?)?;
 let mut rows=data.lines();
 if rows.next()!=Some("frame,elapsed_ms,frame_ms,draws"){return Err("bad frame log".into())}
 let mut ms=Vec::<f32>::new();
 for line in rows {
 let cols:Vec<_>=line.split(',').collect();
 if cols.len()!=4 || cols[0].parse::<usize>()?!=ms.len()+1{return Err("malformed or missing frame".into())}
 let v=cols[2].parse::<f32>()?;
 if !v.is_finite() || v<=0.0{return Err("invalid interval".into())}
 ms.push(v);
 }
 let n=ms.len();
 if let Some([one,tenth,worst])=frame_lows(ms.iter().copied()){
 println!("all_presents={} low_1_fps={:.3} low_0.1_fps={:.3} worst_ms={:.3} within_60hz={} over_100ms={}",n,1000./one,1000./tenth,worst,ms.iter().filter(|&&x|x<=1000./60.).count(),ms.iter().filter(|&&x|x>100.).count());
 }else{println!("insufficient samples ({n}/100)")}
 Ok(())
}
