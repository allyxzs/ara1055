.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1055 demo
serve: build
	./bin/ara1055 serve
grafico: build
	./bin/ara1055 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1055 grafico /tmp/ara1055-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1055-grafico-check.svg
	./bin/ara1055 demo > /dev/null
	./bin/ara1055 monitor exemplo/materiais.json > /dev/null
clean:
	cargo clean
