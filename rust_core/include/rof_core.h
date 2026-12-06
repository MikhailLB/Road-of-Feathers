#ifndef ROF_CORE_H
#define ROF_CORE_H

#include <stdint.h>

int32_t rof_init(const char *blob);
char *rof_export_save(void);
void rof_free(char *ptr);

char *rof_text(uint32_t id);
char *rof_link(uint32_t id);
int64_t rof_const(uint32_t id);
double rof_geometry(uint32_t axis, uint32_t index);

int32_t rof_get(uint32_t key);
int32_t rof_set(uint32_t key, int32_t value);

int32_t rof_age_verified(void);
int32_t rof_age_submit(uint32_t birth_year, uint32_t current_year);
void rof_reset_progress(void);

int32_t rof_level_begin(int32_t index, uint64_t day);
uint32_t rof_tap(uint32_t cell);
void rof_undo(void);
void rof_clear(void);
uint32_t rof_hint(void);

char *rof_board_json(void);
char *rof_submit_json(void);
char *rof_overview_json(uint64_t day);

#endif
