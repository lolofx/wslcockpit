<script lang="ts">
  import type { BlockContext } from '../registry'
  import { app, display } from '../../state/app.svelte'
  import { launchers, saveLauncher, deleteLauncher } from '../../state/launchers.svelte'
  import { availableIn, launcherId, commandLines, type Launcher } from '../../launchers/model'
  import { sendLines } from '../send'
  import { confirmAction } from '../../ui/feedback.svelte'
  import Dialog from '../../ui/Dialog.svelte'
  import Button from '../../ui/Button.svelte'
  import { t } from '../../i18n/index.svelte'

  let { distro, run, terminals = [], project }: BlockContext = $props()

  const list = $derived(launchers.doc.launchers.filter((l) => availableIn(l, project ? null : distro, project)))
  // Distribution des nouveaux terminaux WSL quand la commande n'en impose pas.
  let pick = $state('')
  const target = $derived(pick || distro || app.distros[0]?.name || '')
  let sendTo = $state('')
  let edit = $state<Launcher | null>(null)

  const blank = (): Launcher => ({ id: launcherId(), name: '', target: 'wsl', command: '', ...(project ? { project } : {}) })
  const where = (l: Launcher) => (l.target === 'windows' ? t('launchers.targetWindows') : l.distro ? display(l.distro) : t('launchers.anyDistro'))

  const start = (l: Launcher) => run?.(l, l.distro || target)
  const send = (l: Launcher) => {
    if (sendTo) void sendLines(sendTo, commandLines(l.command))
  }
  async function remove(l: Launcher) {
    if (await confirmAction({ title: t('launchers.removeTitle', { name: l.name }), confirmLabel: t('launchers.delete'), danger: true })) await deleteLauncher(l.id)
  }
  async function submit() {
    if (!edit || !edit.name.trim() || !edit.command.trim()) return
    await saveLauncher(edit)
    edit = null
  }
</script>

<div class="cmds">
  <div class="bar">
    <Button onclick={() => (edit = blank())}>{t('blocks.commands.new')}</Button>
    {#if project || !distro}
      <select bind:value={pick} aria-label={t('blocks.commands.distro')} title={t('blocks.commands.distro')}>
        <option value="">{display(target) || t('blocks.commands.distro')}</option>
        {#each app.distros as d (d.name)}<option value={d.name}>{display(d.name)}</option>{/each}
      </select>
    {/if}
    {#if terminals.length}
      <select bind:value={sendTo} aria-label={t('blocks.commands.sendTo')} title={t('blocks.commands.sendTo')}>
        <option value="">{t('blocks.commands.newTerminal')}</option>
        {#each terminals as x (x.id)}<option value={x.id}>{t('blocks.commands.sendIn', { title: x.title })}</option>{/each}
      </select>
    {/if}
  </div>
  {#each list as l (l.id)}
    <div class="item">
      <Button variant="primary" onclick={() => (sendTo ? send(l) : start(l))} title={sendTo ? t('blocks.commands.sendHint') : t('blocks.commands.runHint')}>▶</Button>
      <div class="txt">
        <strong>{l.name}</strong>
        <span class="muted">{where(l)}{l.project ? '' : ' · ' + t('blocks.commands.global')}</span>
        <code>{commandLines(l.command).join('  ⏎  ')}</code>
      </div>
      <Button variant="ghost" onclick={() => (edit = { ...l })}>{t('launchers.edit')}</Button>
      <Button variant="ghost" onclick={() => void remove(l)}>{t('launchers.delete')}</Button>
    </div>
  {:else}
    <p class="muted">{t('blocks.commands.none')}</p>
  {/each}
</div>

{#if edit}
  <Dialog title={launchers.doc.launchers.some((x) => x.id === edit!.id) ? t('launchers.form.editTitle') : t('launchers.form.newTitle')} width={520} onclose={() => (edit = null)}>
    <div class="form">
      <label>{t('launchers.form.name')} <input bind:value={edit.name} placeholder="ssh serveur" /></label>
      <label>{t('launchers.form.runIn')}
        <select bind:value={edit.target}>
          <option value="wsl">{t('launchers.form.targetWsl')}</option>
          <option value="windows">{t('launchers.targetWindows')}</option>
        </select>
      </label>
      {#if edit.target === 'wsl'}
        <label>{t('launchers.form.distro')}
          <select value={edit.distro ?? ''} onchange={(e) => (edit = { ...edit!, distro: e.currentTarget.value || undefined })}>
            <option value="">{t('launchers.form.distroAny')}</option>
            {#each app.distros as d (d.name)}<option value={d.name}>{display(d.name)}</option>{/each}
          </select>
        </label>
      {/if}
      <label>{t('blocks.commands.commands')}
        <textarea rows="5" bind:value={edit.command} placeholder={'ssh serveur\ndocker exec -it app bash'}></textarea>
      </label>
      <p class="muted">{t('blocks.commands.help')}</p>
      {#if project}
        <label class="chk">
          <input type="checkbox" checked={!!edit.project} onchange={(e) => (edit = { ...edit!, project: e.currentTarget.checked ? project : undefined })} />
          {t('blocks.commands.thisProject')}
        </label>
      {/if}
    </div>
    {#snippet footer()}
      <Button variant="primary" disabled={!edit?.name.trim() || !edit?.command.trim()} onclick={() => void submit()}>{t('launchers.form.save')}</Button>
      <Button onclick={() => (edit = null)}>{t('launchers.form.cancel')}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .cmds { padding: var(--sp-2) var(--sp-3); display: grid; gap: var(--sp-2); align-content: start; font-size: var(--fs-sm); }
  .bar { display: flex; gap: var(--sp-2); flex-wrap: wrap; align-items: center; }
  .item { display: flex; align-items: center; gap: var(--sp-2); }
  .txt { flex: 1; min-width: 0; display: grid; }
  .txt code { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text-dim); }
  .muted { color: var(--text-dim); margin: 0; }
  .form { display: grid; gap: var(--sp-2); }
  label { display: grid; gap: 2px; }
  .chk { display: flex; align-items: center; gap: var(--sp-2); }
  textarea { font-family: var(--font-mono, monospace); resize: vertical; }
</style>
