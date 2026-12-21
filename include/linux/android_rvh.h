// SPDX-License-Identifier: GPL-2.0-only
#ifndef _LINUX_ANDROID_RVH_H
#define _LINUX_ANDROID_RVH_H

struct android_rvh_probe {
	struct tracepoint *tp;
	void *probe;
};

/* Distinct restricted hooks with NULL callback data, permanent on success. */
int android_rvh_probe_register_batch(const struct android_rvh_probe *hooks,
				     unsigned int count);

#endif
