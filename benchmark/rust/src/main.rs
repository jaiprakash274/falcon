use std::time::Instant;

#[inline]
fn xorshift64(mut x: i64) -> i64 {
    x ^= x << 13;
    x ^= ((x as u64) >> 7) as i64;
    x ^= x << 17;
    x
}

fn bench_matmul() -> f64 {
    let n: usize = 256;
    let nn: usize = 65536;
    let mut a = Vec::with_capacity(nn);
    let mut b = Vec::with_capacity(nn);
    let mut c = Vec::with_capacity(nn);
    for idx in 0..nn {
        a.push(((idx * 17 + 3) & 255) as f64 / 256.0);
        b.push(((idx * 31 + 7) & 255) as f64 / 256.0);
        c.push(0.0f64);
    }
    let t0 = Instant::now();
    for _ in 0..4 {
        for x in &mut c {
            *x = 0.0;
        }
        for i in 0..n {
            let row = i * n;
            for k in 0..n {
                let aik = a[row + k];
                let krow = k * n;
                for j in 0..n {
                    c[row + j] += aik * b[krow + j];
                }
            }
        }
    }
    let mut sum = 0.0f64;
    for &x in &c {
        sum += x;
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("matmul: ms={ms:.2} chk={}", sum as i64);
    ms
}

fn bench_nbody() -> f64 {
    let n: usize = 256;
    let mut px = Vec::with_capacity(n);
    let mut py = Vec::with_capacity(n);
    let mut pz = Vec::with_capacity(n);
    let mut vx = vec![0.0f64; n];
    let mut vy = vec![0.0f64; n];
    let mut vz = vec![0.0f64; n];
    for i in 0..n {
        px.push((i as f64) * 0.1);
        py.push(((i * 3) as f64) * 0.05);
        pz.push(((i * 7) as f64) * 0.02);
    }
    let dt: f64 = 0.01;
    let t0 = Instant::now();
    for _ in 0..20 {
        for a in 0..n {
            let ax = px[a];
            let ay = py[a];
            let az = pz[a];
            let mut fx = 0.0f64;
            let mut fy = 0.0f64;
            let mut fz = 0.0f64;
            for b in 0..n {
                if a != b {
                    let dx = px[b] - ax;
                    let dy = py[b] - ay;
                    let dz = pz[b] - az;
                    let d2 = dx * dx + dy * dy + dz * dz + 0.0001;
                    let inv = 1.0 / (d2 * d2.sqrt());
                    fx += dx * inv;
                    fy += dy * inv;
                    fz += dz * inv;
                }
            }
            vx[a] += fx * dt;
            vy[a] += fy * dt;
            vz[a] += fz * dt;
        }
        for a in 0..n {
            px[a] += vx[a] * dt;
            py[a] += vy[a] * dt;
            pz[a] += vz[a] * dt;
        }
    }
    let mut s = 0.0f64;
    for i in 0..n {
        s += px[i] + py[i] + pz[i];
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("nbody: ms={ms:.2} chk={}", (s * 1000.0) as i64);
    ms
}

fn bench_sort_bsearch() -> f64 {
    let n: usize = 16384;
    let mut sort_acc: i64 = 0;
    let mut bs_acc: i64 = 0;
    let t0 = Instant::now();
    for r in 0..10i64 {
        let mut a = Vec::with_capacity(n);
        let mut seed: i64 = 991234 + r * 7919;
        for _ in 0..n {
            seed = xorshift64(seed);
            a.push(seed & 1048575);
        }
        a.sort_unstable();
        sort_acc += a[0] + a[n / 2] + a[n - 1];
        if r == 9 {
            for q in 0..200000i64 {
                let target = q.wrapping_mul(1315423911) & 1048575;
                match a.binary_search(&target) {
                    Ok(idx) => bs_acc += idx as i64,
                    Err(ins) => bs_acc += ins as i64,
                }
            }
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("sort_bsearch: ms={ms:.2} chk={}", sort_acc + bs_acc);
    ms
}

fn bench_sieve() -> f64 {
    let n: usize = 2000000;
    let mut total: i64 = 0;
    let t0 = Instant::now();
    for _ in 0..5 {
        let mut flags = Vec::with_capacity(n + 1);
        for _ in 0..=n {
            flags.push(1u8);
        }
        flags[0] = 0;
        flags[1] = 0;
        let mut p: usize = 2;
        while p * p <= n {
            if flags[p] != 0 {
                let mut m = p * p;
                while m <= n {
                    flags[m] = 0;
                    m += p;
                }
            }
            p += 1;
        }
        let mut cnt: i64 = 0;
        for i in 2..=n {
            if flags[i] != 0 {
                cnt += 1;
            }
        }
        total += cnt;
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("sieve: ms={ms:.2} chk={total}");
    ms
}

fn bench_hash_probe() -> f64 {
    let cap: usize = 524288;
    let mask: i64 = 524287;
    let mut keys = Vec::with_capacity(cap);
    let mut vals = Vec::with_capacity(cap);
    for _ in 0..cap {
        keys.push(-1i64);
        vals.push(0i64);
    }
    let t0 = Instant::now();
    for i in 0..200000i64 {
        let key = (i.wrapping_mul(2654435761) ^ 1515870810) & 2147483647;
        let mut slot = ((key.wrapping_mul(-7046029254386353131i64)) >> 45) & mask;
        loop {
            let cur = keys[slot as usize];
            if cur == -1 || cur == key {
                keys[slot as usize] = key;
                vals[slot as usize] = i + 1;
                break;
            }
            slot = (slot + 1) & mask;
        }
    }
    let mut acc: i64 = 0;
    for q in 0..400000i64 {
        let key = (q.wrapping_mul(2654435761) ^ 1515870810) & 2147483647;
        let mut slot = ((key.wrapping_mul(-7046029254386353131i64)) >> 45) & mask;
        loop {
            let cur = keys[slot as usize];
            if cur == key {
                acc += vals[slot as usize];
                break;
            }
            if cur == -1 {
                break;
            }
            slot = (slot + 1) & mask;
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("hash_probe: ms={ms:.2} chk={acc}");
    ms
}

fn bench_loop_100m() -> f64 {
    let t0 = Instant::now();
    let mut acc: i64 = 1;
    let mut i: i64 = 0;
    while i < 100_000_000 {
        acc = (acc.wrapping_mul(1_103_515_245).wrapping_add(12_345).wrapping_add(i)) & 2_147_483_647;
        i += 1;
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("loop_100m: ms={ms:.2} chk={acc}");
    ms
}

fn main() {
    let m1 = bench_matmul();
    let m2 = bench_nbody();
    let m3 = bench_sort_bsearch();
    let m4 = bench_sieve();
    let m5 = bench_hash_probe();
    let m6 = bench_loop_100m();
    println!("total_ms={:.2}", m1 + m2 + m3 + m4 + m5 + m6);
}
