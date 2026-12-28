// SPDX-License-Identifier: GPL-3.0-or-later
// C interface to the Unikey-RS engine. All strings are UTF-8.
#ifndef UNIKEY_H
#define UNIKEY_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct UnikeyEngine UnikeyEngine;

/// Input methods: 0 Telex, 1 Simple Telex, 2 Simple Telex 2, 3 VNI.
/// Engine built from ~/.config/unikey-rs/config.toml (defaults if missing).
UnikeyEngine *unikey_engine_new(void);
void unikey_engine_free(UnikeyEngine *engine);
/// Re-read the config file and apply it. Ends the current word.
void unikey_engine_reload(UnikeyEngine *engine);
void unikey_engine_reset(UnikeyEngine *engine);

/// Feed one printable ASCII character. Returns 1 when the engine rewrote the word:
/// delete `*backspaces` characters of the current word, then append `out`. Returns 0 when
/// the character should simply be appended. `out` is always NUL-terminated.
int unikey_engine_process_char(UnikeyEngine *engine, uint32_t ch, size_t *backspaces,
                               char *out, size_t cap);
/// Same for a Backspace key press.
int unikey_engine_process_backspace(UnikeyEngine *engine, size_t *backspaces, char *out,
                                    size_t cap);

/// 1 if `ch` ends a word (space, punctuation, control), so the composition is committed.
int unikey_char_ends_word(uint32_t ch);

/// Settings stored in the shared config file.
int unikey_config_input_method(void);
int unikey_config_modern_tone(void);
void unikey_config_set_input_method(int method);
void unikey_config_set_modern_tone(int modern);

#ifdef __cplusplus
}
#endif
#endif
