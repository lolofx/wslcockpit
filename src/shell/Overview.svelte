<script lang="ts">
  import { t } from '../i18n/index.svelte'
  import { app, display, act, size, stateLabel } from '../state/app.svelte'
  import { distroMenu } from './menus'
  import Button from '../ui/Button.svelte'
  import Badge from '../ui/Badge.svelte'
  import Menu from '../ui/Menu.svelte'
  import Icon from '../icons/Icon.svelte'
  import { distroIcon } from '../state/icons.svelte'

  import { layouts, layoutFor } from '../state/layouts.svelte'
  import { viewKey, summarizeBlocks } from '../workspace/model'

  let { open, openView }: { open: (name: string) => void; openView: (id: string) => void } = $props()
  const SUMMARY: Record<string, string> = { 'terminal:wsl': 'terminalWsl', 'terminal:powershell': 'terminalPs' }
  const summary = (id: string) => summarizeBlocks(layoutFor(viewKey(id))).map((e) => t(`shell.overview.summary.${SUMMARY[e.key] ?? e.key}`, { count: e.count })).join(' · ')
</script>

{#if !app.loaded}
  <p class="dim">{t('shell.overview.loading')}</p>
{:else if app.distros.length === 0}
  <p class="dim">{t('shell.overview.empty')}</p>
  <Button variant="primary" onclick={() => (app.ops = { mode: 'create', source: '' })}>{t('shell.overview.create')}</Button>
{:else}
  {#if layouts.doc.views.length}<h2>{t('shell.overview.distros')}</h2>{/if}
  <div class="grid">
    {#each app.distros as d (d.name)}
      {@const running = d.state === 'running'}
      <article class="card">
        <button class="name" onclick={() => open(d.name)} title={t('shell.overview.open')}>
          <Icon spec={distroIcon(d.name)} label={display(d.name)} size={26} />
          <span class="dot" class:on={running}></span>
          <strong>{display(d.name)}</strong>
        </button>
        <div class="badges">
          <Badge tone={running ? 'success' : 'neutral'}>{stateLabel(d.state)}</Badge>
          <Badge>WSL{d.version}</Badge>
          {#if d.is_default}<Badge tone="accent">{t('shell.overview.default')}</Badge>{/if}
        </div>
        <div class="meta dim">
          {#if d.vhdx_bytes !== null}VHDX {size(d.vhdx_bytes)}{/if}
          {#if app.mon?.disks[d.name]} · {t('shell.overview.disk', { used: size(app.mon.disks[d.name][0]), total: size(app.mon.disks[d.name][1]) })}{/if}
        </div>
        <div class="foot">
          {#if running}
            <Button onclick={() => act('stop', d.name)} disabled={app.busy !== null}>{t('shell.overview.stop')}</Button>
          {:else}
            <Button variant="primary" onclick={() => act('start', d.name)} disabled={app.busy !== null || d.state === 'installing'}>{t('shell.overview.start')}</Button>
          {/if}
          <Menu items={distroMenu(d)} label={t('shell.top.actionsOf', { name: display(d.name) })} />
        </div>
      </article>
    {/each}
  </div>
{/if}

{#if app.loaded && layouts.doc.views.length}
  <h2>{t('shell.overview.views')}</h2>
  <div class="grid">
    {#each layouts.doc.views as v (v.id)}
      <article class="card">
        <button class="name" onclick={() => openView(v.id)} title={t('shell.overview.openView')}>
          <Icon spec={v.icon ?? null} label={v.name} size={26} />
          <strong>{v.name}</strong>
        </button>
        <div class="meta dim">{summary(v.id) || t('shell.overview.viewEmpty')}</div>
      </article>
    {/each}
  </div>
{/if}

<style>
  h2 { margin: var(--sp-4) 0 var(--sp-2); font-size: var(--fs-md, 1rem); color: var(--text-dim); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: var(--sp-3); }
  .card { display: grid; gap: var(--sp-2); padding: var(--sp-4); background: var(--surface-1); border: 1px solid var(--border); border-radius: var(--radius-lg); transition: border-color var(--dur), box-shadow var(--dur), transform var(--dur) var(--ease); }
  .card:hover { border-color: var(--accent); box-shadow: var(--shadow); transform: translateY(-1px); }
  .name { display: flex; align-items: center; gap: var(--sp-2); border: 0; background: none; padding: 0; color: var(--text); font: inherit; cursor: pointer; text-align: left; min-width: 0; }
  .name:hover strong { text-decoration: underline; }
  strong { overflow-wrap: anywhere; }
  .dot { width: 10px; height: 10px; border-radius: 50%; background: var(--text-dim); flex: none; }
  .dot.on { background: var(--success); }
  .badges { display: flex; flex-wrap: wrap; gap: var(--sp-1); }
  .meta { font-size: var(--fs-sm); min-height: 1.2em; }
  .dim { color: var(--text-dim); }
  .foot { display: flex; justify-content: space-between; align-items: center; margin-top: var(--sp-1); }
</style>
