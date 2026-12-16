# ARA 747 — Build Reprodutível
.PHONY: build test demo comparar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara747 demo

comparar: build
	./bin/ara747 comparar exemplo/build-a.json exemplo/build-b.json

serve: build
	./bin/ara747 serve

grafico: build
	./bin/ara747 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara747 grafico /tmp/grafico-747.svg
	diff assets/grafico.svg /tmp/grafico-747.svg
	./bin/ara747 demo > /dev/null
	./bin/ara747 comparar exemplo/build-a.json exemplo/build-b.json > /dev/null

clean:
	cargo clean
