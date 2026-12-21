# StoryForge Makefile
#
# 常用目标:
#   make             等价 make dist(release 构建并导出到 dist/)
#   make release     仅 release 构建
#   make debug       调试构建
#   make check       编译检查
#   make test        运行测试
#   make run         运行服务(cargo run -- run)
#   make dist        release 构建 + 导出到 dist/
#   make clean       清理 target/
#   make clean-dist  删除 dist/
#
# 在项目根目录执行时,dist/ 即 D:\开源项目\AStoryForge\StoryForge\dist。
# Linux 下二进制无 .exe,会导出 target/release/StoryForge。

CARGO ?= cargo
APP   := StoryForge
DIST  ?= dist

ifeq ($(OS),Windows_NT)
BIN := target/release/$(APP).exe
else
BIN := target/release/$(APP)
endif

.DEFAULT_GOAL := dist
.PHONY: all release debug check test run dist clean clean-dist

all: dist

release:
	$(CARGO) build --release

debug:
	$(CARGO) build

check:
	$(CARGO) check

test:
	$(CARGO) test

run:
	$(CARGO) run -- run

dist: release
ifeq ($(OS),Windows_NT)
	@powershell -NoProfile -Command "New-Item -ItemType Directory -Force -Path '$(DIST)' | Out-Null"
	@powershell -NoProfile -Command "Copy-Item -Force '$(BIN)' '$(DIST)' -ErrorAction Stop"
	@powershell -NoProfile -Command "Copy-Item -Force 'config.yaml' '$(DIST)' -ErrorAction Stop"
	@powershell -NoProfile -Command "if (Test-Path 'README.md') { Copy-Item -Force 'README.md' '$(DIST)' }"
	@powershell -NoProfile -Command "Write-Host ('[dist] ' + (Resolve-Path '$(DIST)').Path)"
else
	@mkdir -p "$(DIST)"
	@cp -f "$(BIN)" "$(DIST)/"
	@cp -f "config.yaml" "$(DIST)/"
	@if [ -f README.md ]; then cp -f README.md "$(DIST)/"; fi
	@echo "[dist] $(abspath $(DIST))"
endif

clean:
	$(CARGO) clean

clean-dist:
ifeq ($(OS),Windows_NT)
	@powershell -NoProfile -Command "if (Test-Path '$(DIST)') { Remove-Item -Recurse -Force '$(DIST)' }"
else
	@rm -rf "$(DIST)"
endif
