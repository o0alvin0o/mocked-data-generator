<script lang="ts">
  import {z} from "zod";

  // Simple validation schema
  const schema = z.object({
    vendor: z.enum(["mysql", "postgres", "mongo"]),
    host: z.string().min(1, "Host is required"),
    port: z.number().min(1).max(65535),
    username: z.string().min(1, "Username is required"),
    password: z.string().min(1, "Password is required"),
    schema: z.string().min(1, "Database name is required"),
  });

  // Form state
  let vendor = $state("mysql");
  let host = $state("localhost");
  let port = $state(3306);
  let username = $state("");
  let password = $state("");
  let schemaName = $state("devices_db");

  let errors = $state<Record<string, string>>({});
  let isSubmitting = $state(false);

  function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    errors = {};
    isSubmitting = true;

    // Validate
    const result = schema.safeParse({
      vendor,
      host,
      port,
      username,
      password,
      schema: schemaName,
    });

    if (!result.success) {
      // Convert Zod errors to simple object
      result.error.issues.forEach((err) => {
        if (err.path[0]) {
          errors[err.path[0] as string] = err.message;
        }
      });
      isSubmitting = false;
      return;
    }

    // Success!
    console.log("✅ Form is valid!", result.data);
    // Later: await invoke("test_connection", result.data)

    setTimeout(() => {
      isSubmitting = false;
    }, 1000);
  }

  // Dark mode toggle

</script>

<div class="container mx-auto p-8 max-w-2xl">
  <!-- Header with title and dark mode toggle -->
  <div class="flex items-center justify-between mb-8">
    <h1 class="h1">Database Connection</h1>

    <!-- Dark Mode Toggle Button -->
    <button
        type="button"
        class="btn variant-ghost-surface"
        aria-label="Toggle dark mode"
    >
    </button>
  </div>

  <div class="card p-6">
    <form onsubmit={handleSubmit} class="space-y-4">

      <!-- Vendor -->
      <label class="label">
        <span>Database Type</span>
        <select class="select" bind:value={vendor}>
          <option value="mysql">MySQL</option>
          <option value="postgres">PostgreSQL</option>
          <option value="mongo">MongoDB</option>
        </select>
        {#if errors.vendor}
          <span class="text-error-500 text-sm">{errors.vendor}</span>
        {/if}
      </label>

      <!-- Host -->
      <label class="label">
        <span>Host</span>
        <input
            class="input"
            type="text"
            bind:value={host}
            placeholder="localhost"
        />
        {#if errors.host}
          <span class="text-error-500 text-sm">{errors.host}</span>
        {/if}
      </label>

      <!-- Port -->
      <label class="label">
        <span>Port</span>
        <input
            class="input"
            type="number"
            bind:value={port}
            placeholder="3306"
        />
        {#if errors.port}
          <span class="text-error-500 text-sm">{errors.port}</span>
        {/if}
      </label>

      <!-- Username -->
      <label class="label">
        <span>Username</span>
        <input
            class="input"
            type="text"
            bind:value={username}
            placeholder="root"
        />
        {#if errors.username}
          <span class="text-error-500 text-sm">{errors.username}</span>
        {/if}
      </label>

      <!-- Password -->
      <label class="label">
        <span>Password</span>
        <input
            class="input"
            type="password"
            bind:value={password}
            placeholder="••••••••"
        />
        {#if errors.password}
          <span class="text-error-500 text-sm">{errors.password}</span>
        {/if}
      </label>

      <!-- Schema -->
      <label class="label">
        <span>Database Name</span>
        <input
            class="input"
            type="text"
            bind:value={schemaName}
            placeholder="my_database"
        />
        {#if errors.schema}
          <span class="text-error-500 text-sm">{errors.schema}</span>
        {/if}
      </label>

      <!-- Submit Button -->
      <button
          type="submit"
          class="ig-btn preset-filled rounded-2xl"
          disabled={isSubmitting}
      >
        {isSubmitting ? "Connecting..." : "Test Connection"}
      </button>
    </form>
  </div>
</div>
