/* SPDX-License-Identifier: GPL-2.0-only */
#ifndef _LINUX_LRU_REFS_H
#define _LINUX_LRU_REFS_H

#include <linux/mmzone.h>
#include <linux/page-flags.h>

/**
 * lru_get_refs_flags - Return LRU referenced / access count from folio flags.
 * @flags: folio flags
 *
 * Reads the LRU referenced count set by lru_set_refs_flags().
 */
static inline unsigned int lru_get_refs_flags(unsigned long flags)
{
	unsigned int refs;

	/* Decode the per-folio reference state. */
	refs  = !!(flags & BIT(PG_referenced));
	refs |= !!(flags & BIT(PG_workingset)) << 1;
	refs |= ((flags & LRU_REFS_MASK) >> LRU_REFS_PGOFF) << 2;
	return refs;
}

static inline unsigned int folio_lru_refs(const struct folio *folio)
{
	return lru_get_refs_flags(READ_ONCE(*const_folio_flags(folio, 0)));
}

/*
 * Referenced at least twice. Unlike lru_refs_is_active() this is not
 * bounds-checked: folio_inc_lru_refs() evaluates refs unclamped.
 */
static inline bool lru_refs_is_workingset(unsigned int refs)
{
	return refs >= LRU_REFS_WORKINGSET;
}

/**
 * folio_test_workingset - Test if a folio is in the workingset.
 * @folio: the folio
 *
 * A folio is workingset when its LRU refs count reaches
 * LRU_REFS_WORKINGSET. Under the classical LRU flag encoding,
 * this is just testing the PG_workingset bit.
 *
 * Return: true if the folio is workingset.
 */
static __always_inline bool folio_test_workingset(const struct folio *folio)
{
	return lru_refs_is_workingset(folio_lru_refs(folio));
}

#endif /* _LINUX_LRU_REFS_H */
