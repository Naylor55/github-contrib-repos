<script setup lang="ts">
import { computed, ref } from 'vue'
import type { RepoAgg } from '../types'

const props = defineProps<{ repos: RepoAgg[] }>()

type SortKey = 'total' | 'stars' | 'name'
const sortKey = ref<SortKey>('total')
const sortDesc = ref(true)

function toggleSort(key: SortKey) {
  if (sortKey.value === key) {
    sortDesc.value = !sortDesc.value
  } else {
    sortKey.value = key
    sortDesc.value = key !== 'name'
  }
}

const sorted = computed(() => {
  const list = [...props.repos]
  const dir = sortDesc.value ? -1 : 1
  list.sort((a, b) => {
    if (sortKey.value === 'name') return a.nameWithOwner.localeCompare(b.nameWithOwner) * -dir
    return (a[sortKey.value] - b[sortKey.value]) * dir
  })
  return list
})

</script>

<template>
  <table class="repo-table">
    <thead>
      <tr>
        <th class="sortable" @click="toggleSort('name')">
          仓库
          <span v-if="sortKey === 'name'" class="arrow">{{ sortDesc ? '↓' : '↑' }}</span>
        </th>
        <th class="col-lang">主语言</th>
        <th class="sortable col-num" @click="toggleSort('stars')">
          Star
          <span v-if="sortKey === 'stars'" class="arrow">{{ sortDesc ? '↓' : '↑' }}</span>
        </th>
        <th class="sortable col-num" @click="toggleSort('total')">
          贡献次数
          <span v-if="sortKey === 'total'" class="arrow">{{ sortDesc ? '↓' : '↑' }}</span>
        </th>
        <th class="col-years">贡献年份</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in sorted" :key="r.nameWithOwner">
        <td>
          <a :href="r.url" target="_blank" rel="noopener">{{ r.nameWithOwner }}</a>
          <span v-if="r.isFork" class="fork-badge" title="这是一个 fork 仓库">fork</span>
          <p v-if="r.description" class="desc" :title="r.description">{{ r.description }}</p>
        </td>
        <td class="col-lang muted">{{ r.language ?? '—' }}</td>
        <td class="col-num">{{ r.stars.toLocaleString() }}</td>
        <td class="col-num"><b>{{ r.total }}</b></td>
        <td class="col-years">
          <span
            v-for="y in r.years"
            :key="y.year"
            class="year-badge"
            :title="`${y.year} 年贡献 ${y.count} 次`"
          >
            {{ y.year }}·{{ y.count }}
          </span>
        </td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
.repo-table {
  width: 100%;
  border-collapse: collapse;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  overflow: hidden;
}

.repo-table th,
.repo-table td {
  padding: 10px 12px;
  text-align: left;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

.repo-table thead th {
  background: var(--thead-bg);
  font-size: 13px;
  color: var(--text-muted);
  white-space: nowrap;
  cursor: default;
}

.sortable {
  cursor: pointer;
  user-select: none;
}

.sortable:hover {
  color: var(--text);
}

.arrow {
  color: var(--accent);
}

.col-num {
  text-align: right;
  white-space: nowrap;
}

.col-lang {
  white-space: nowrap;
}

.col-years {
  max-width: 280px;
}

.muted {
  color: var(--text-muted);
}

.desc {
  margin: 2px 0 0;
  color: var(--text-muted);
  font-size: 12px;
  max-width: 420px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.fork-badge {
  display: inline-block;
  margin-left: 6px;
  padding: 0 6px;
  border: 1px solid var(--border);
  border-radius: 999px;
  font-size: 11px;
  color: var(--text-muted);
}

.year-badge {
  display: inline-block;
  margin: 2px 4px 2px 0;
  padding: 1px 7px;
  border-radius: 999px;
  background: var(--badge-bg);
  color: var(--accent);
  font-size: 11px;
  white-space: nowrap;
}

.repo-table tbody tr:last-child td {
  border-bottom: none;
}

.repo-table tbody tr:hover {
  background: var(--hover-bg);
}
</style>
