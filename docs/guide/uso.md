# Uso

Inclua `rats-input` no manifesto do consumidor. No checkout integrado, mantenha
os crates rats lado a lado e siga as revisões registradas no seu projeto.
Use uma revisão publicada na `main` ao preparar uma versão estável.

Use `Event::Key` para atalhos e `Event::Text` para texto confirmado. `Composition` representa a edição IME, `Paste` a colagem, `ClipboardError` o erro de clipboard e `DroppedFile` um arquivo arrastado para a interface.
