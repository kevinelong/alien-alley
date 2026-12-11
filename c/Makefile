# Alien Alley - C/raylib port. Tested with w64devkit 2.12 + raylib 6.2 (MinGW).
CC ?= gcc
RAYLIB_DIR ?= raylib
CFLAGS ?= -O2 -std=c11 -Wall -Wextra
CPPFLAGS += -I$(RAYLIB_DIR)/include
LDFLAGS += -L$(RAYLIB_DIR)/lib
LDLIBS += -lraylib -lopengl32 -lgdi32 -lwinmm

alien_alley.exe: alien_alley.c
	$(CC) $(CFLAGS) $(CPPFLAGS) $< $(LDFLAGS) $(LDLIBS) -o $@

run: alien_alley.exe
	./alien_alley.exe --assets ../assets

clean:
	rm -f alien_alley.exe

.PHONY: run clean
