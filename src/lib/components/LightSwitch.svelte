<script lang="ts">
  import { onMount } from 'svelte';

  let isDark = $state(false);

  onMount(() => {
    // Check localStorage or default to light
    const savedMode = localStorage.getItem('mode') || 'light';
    isDark = savedMode === 'dark';
  });

  function toggle() {
    isDark = !isDark;
    const mode = isDark ? 'dark' : 'light';

    // Update HTML attribute
    document.documentElement.setAttribute('data-mode', mode);

    // Save to localStorage
    localStorage.setItem('mode', mode);
  }
</script>

<svelte:head>
  <script>
    // Set mode before page renders to avoid flash
    const mode = localStorage.getItem('mode') || 'light';
    document.documentElement.setAttribute('data-mode', mode);
  </script>
</svelte:head>

<button
    type="button"
    onclick={toggle}
    class="btn variant-ghost"
    aria-label="Toggle dark mode"
>
  {#if isDark}
    ☀️ Light
  {:else}
    🌙 Dark
  {/if}
</button>