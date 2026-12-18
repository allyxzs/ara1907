.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1907 demo
grafico: build
	./bin/ara1907 grafico assets/grafico.svg
serve: build
	./bin/ara1907 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1907 grafico /tmp/ara1907-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1907-grafico-check.svg
	./bin/ara1907 demo > /dev/null
	./bin/ara1907 plan exemplo/levain.json > /dev/null
clean:
	cargo clean
