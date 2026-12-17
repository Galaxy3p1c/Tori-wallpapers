// Tori Wallpaper — copia del comando de instalación.
document.querySelectorAll('[data-copy]').forEach((btn) => {
  btn.addEventListener('click', async () => {
    const text = document.getElementById(btn.dataset.copy).textContent.trim();
    try {
      await navigator.clipboard.writeText(text);
      btn.textContent = 'Copiado';
    } catch {
      btn.textContent = 'Selecciona y copia';
    }
    setTimeout(() => { btn.textContent = 'Copiar'; }, 1800);
  });
});
