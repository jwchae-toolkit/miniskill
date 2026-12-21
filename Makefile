.PHONY: install
install:
	cargo build --release
	cp target/release/sskills $(HOME)/toolkit/sskills
