.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1459 demo
grafico:
	./bin/ara1459 grafico assets/grafico.svg
serve:
	./bin/ara1459 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1459 grafico /tmp/ara1459-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1459-grafico-check.svg
	./bin/ara1459 demo > /dev/null
	./bin/ara1459 evaluate exemplo/alerts.json > /dev/null
clean:
	cargo clean
