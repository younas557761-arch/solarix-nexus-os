CARGO ?= cargo
TARGET := x86_64-unknown-none

.PHONY: check fmt clean
check:
	$(CARGO) check --workspace --target $(TARGET)
fmt:
	$(CARGO) fmt --all -- --check
clean:
	$(CARGO) clean
