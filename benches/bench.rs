use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use headernamebench::{header_to_lower, header_to_lower_optimized};

fn valid_headers() -> Vec<&'static [u8]> {
    vec![
        b"Content-Type",
        b"User-Agent",
        b"Accept-Encoding",
        b"X-Forwarded-For",
        b"Authorization",
        b"Set-Cookie",
        b"Cache-Control",
        b"Host",
        b"Referer",
        b"Connection",
        b"Accept",
        b"Accept-Language",
        b"Cookie",
        b"Upgrade-Insecure-Requests",
        b"Pragma",
        b"Via",
        b"X-Requested-With",
        b"X-Frame-Options",
        b"X-XSS-Protection",
        b"X-Content-Type-Options",
    ]
}

fn invalid_headers() -> Vec<&'static [u8]> {
    vec![
        b"Content-Type\xFF",
        b"User-Agent\x80",
        b"Accept-Encoding\x00",
        b"X-Forwarded-For\xFE",
        b"Authorization\x01",
        b"Set-Cookie\x7F",
        b"Cache-Control\xF0",
        b"Host\x10",
        b"Referer\xC0",
        b"Connection\xA0",
    ]
}

fn bench_header_to_lower(c: &mut Criterion) {
    let mut group = c.benchmark_group("header_to_lower_vs_optimized");

    let valid = valid_headers();
    let invalid = invalid_headers();

    group.bench_function("header_to_lower_valid", |b| {
        b.iter(|| {
            for header in &valid {
                black_box(header_to_lower(black_box(header)));
            }
        });
    });

    group.bench_function("header_to_lower_optimized_valid", |b| {
        b.iter(|| {
            for header in &valid {
                black_box(header_to_lower_optimized(black_box(header)));
            }
        });
    });

    group.bench_function("header_to_lower_invalid", |b| {
        b.iter(|| {
            for header in &invalid {
                black_box(header_to_lower(black_box(header)));
            }
        });
    });

    group.bench_function("header_to_lower_optimized_invalid", |b| {
        b.iter(|| {
            for header in &invalid {
                black_box(header_to_lower_optimized(black_box(header)));
            }
        });
    });

    // to check optimization impact on where it does not optimize for

    group.bench_function("header_to_lower_host", |b| {
        b.iter(|| {
            black_box(header_to_lower(black_box(b"Host")));
        });
    });

    group.bench_function("header_to_lower_optimized_host", |b| {
        b.iter(|| {
            black_box(header_to_lower_optimized(black_box(b"Host")));
        });
    });

    group.finish();
}

criterion_group!(benches, bench_header_to_lower);
criterion_main!(benches);
