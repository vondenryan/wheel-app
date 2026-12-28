# Wheel App

Substituto do G HUB para o volante Logitech G920 no Windows.

- **Combinações:** dois ou mais botões juntos funcionam como um botão novo, ativo só enquanto todos estão pressionados.
- **Perfis:** funções, rotação e força por perfil, com troca automática quando o jogo ganha o foco.
- **Troca de modo:** coloca o volante em modo PC sem o G HUB aberto, inclusive depois de religar o cabo.

## Interface

Em **Volante**, ajuste a rotação e a força, confira os pedais e veja o ângulo do volante. Clique em um botão no desenho para abrir a atribuição dele.

- **Botões** permite escolher primeiro um botão ou uma tecla, arrastar teclas e gravar atalhos. Na aba Combinações, escolha pelo menos dois botões, defina o atalho e salve. Durante a edição, o envio de teclas fica pausado enquanto a janela está em foco.
- **Pedais** registra os máximos desde a entrada nessa tela. Para repetir o teste, solte os pedais e clique em Zerar máximos.
- Em **Perfis → Jogos instalados**, selecione um jogo, confira os executáveis e crie um perfil ou vincule um existente. A busca local lê manifestos da Steam e Epic Games e pastas comuns de jogos em discos fixos. A Steam pode fornecer capas do cache local. A detecção é aproximada e não executa os jogos.
- Em **Meus perfis**, use **Vincular jogo** para associar um jogo ao perfil ativo. Para jogos ausentes, escolha **Novo perfil**, crie um perfil manual e abra **Editar executáveis**. O menu no canto superior direito troca o perfil em qualquer tela.

## O que saber antes de usar

- **Não desinstale o G HUB, só feche-o.** O force feedback dos jogos vem de uma DLL e de drivers da Logitech que ele instala, e a troca de modo usa um desses drivers.
- **O jogo continua recebendo os botões originais do volante.** Remova no jogo a função dos botões que você usar aqui e associe lá as teclas enviadas pelo app.
- **Jogo aberto como administrador** só recebe as teclas se o app também estiver como administrador.
- **Curvas de sensibilidade e pedais combinados** não existem aqui: exigiriam um volante virtual.

## Validado em um G920 real (rev. 96.04)

Botões do volante, combinações, pedais, direção, rotação, força e reconexão com o G HUB fechado. Falta conferir o câmbio H e o force feedback dentro de um jogo.

## Desenvolvimento

Requer Rust, Node e as Ferramentas de Build do Visual Studio.

| Comando | O que faz |
| --- | --- |
| `npm run dev` | Interface no navegador, com volante simulado (`mockInput(['a','b'], ['1'])` no console) |
| `npm run tauri dev` | App completo |
| `npm test` | Testes do Rust; um deles envia a tecla F24 ao Windows |
| `cargo run -p wheel-device --example probe` | Mostra a rotação e a força atuais do volante |
| `npm run tauri build` | Executável e instalador em `target/release` |

## Estrutura

- `crates/core`: motor de combinações e perfis. Não conhece hardware nem Windows.
- `crates/device`: periféricos. `g920.rs` descreve os controles e lê os relatórios, `hidpp.rs` ajusta rotação e força, `mode_switch.rs` troca o modo.
- `src-tauri`: threads, envio de teclas, arquivo de perfis e bandeja.
- `src`: interface. `lib/store.svelte.ts` guarda o estado e grava as mudanças, `lib/layout.ts` diz onde cada botão fica no desenho e `screens` tem uma tela por arquivo.

Para outro periférico, crie um módulo em `crates/device` com a lista de controles e um `decode`. Os identificadores têm prefixo (`g920/a`), então o motor já aceita combinações entre aparelhos. Falta fazer `runtime.rs` abrir mais de um dispositivo e adaptar a visão geral em `screens/Home.svelte`, o desenho em `lib/DeviceArt.svelte` e as etiquetas em `lib/ControlMap.svelte`.
