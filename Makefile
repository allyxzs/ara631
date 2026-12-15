# ARA 631 — Ponte de Pagamentos
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara631 demo

serve: build
	./bin/ara631 serve

grafico: build
	./bin/ara631 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara631 grafico /tmp/grafico-631.svg
	diff assets/grafico.svg /tmp/grafico-631.svg

clean:
	cargo clean
