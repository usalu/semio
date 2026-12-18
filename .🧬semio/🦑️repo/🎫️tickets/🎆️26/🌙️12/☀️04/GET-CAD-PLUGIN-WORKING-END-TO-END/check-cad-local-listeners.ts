const ports = [6020, 6120, 16320];
await Promise.all(ports.map(async port => {
  try {
    const result = await fetch(`http://127.0.0.1:${port}/`, {
      method: "HEAD",
      redirect: "manual",
      signal: AbortSignal.timeout(1500),
    });
    console.log(JSON.stringify({ port, status: result.status }));
  } catch (error) {
    console.log(JSON.stringify({ port, code: error.code ?? error.name }));
  }
}));
