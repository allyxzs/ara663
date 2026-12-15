# ARA 663 — Calendário Editorial Automático
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara663 demo

serve: build
	./bin/ara663 serve

grafico: build
	./bin/ara663 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara663 demo > /dev/null
	./bin/ara663 planejar exemplo/calendario.json > /dev/null
	./bin/ara663 exportar-ics exemplo/calendario.json > /dev/null
	./bin/ara663 exportar-csv exemplo/calendario.json > /dev/null
	./bin/ara663 grafico /tmp/grafico-663.svg
	diff assets/grafico.svg /tmp/grafico-663.svg

clean:
	cargo clean
