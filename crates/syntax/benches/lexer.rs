use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use superschema_syntax::lexer::Lexer;
use superschema_syntax::token::Token;

fn lexer_benchmark(c: &mut Criterion) {
    let source = r#"
enum Color {
    Red,
    Green,
    Blue,
}

struct Point {
    x: Int,
    y: Int,
}

struct Person {
    name: String,
    age: Int,
    favorite_color: Color,
}

enum Shape {
    Circle { radius: Float },
    Rectangle { width: Float, height: Float },
}

struct Canvas {
    width: Int,
    height: Int,
    _shapes: _Shape,
    background: Color,
}
"#;

    let mut group = c.benchmark_group("lexer");
    group.throughput(Throughput::Bytes(source.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("lexer"), &source, |b, source| {
        b.iter(|| {
            let mut lexer = Lexer::new(black_box(source));
            loop {
                lexer.advance();
                if lexer.token() == Token::Eof {
                    break;
                }
            }
        })
    });
    group.finish();
}

criterion_group!(benches, lexer_benchmark);
criterion_main!(benches);
