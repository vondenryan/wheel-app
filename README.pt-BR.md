# Wheel App

[English](README.md)

Configure o **Logitech G920 Driving Force no Windows** e troque de perfil automaticamente quando um jogo ganhar o foco. Cada perfil guarda a rotação, a força do volante, os atalhos de teclado e as combinações de botões.

![Tela do G920 com ângulo de direção, ajustes de rotação e força e indicadores dos pedais com dados simulados](docs/images/wheel-app.png)

## Primeiros passos

1. **Mantenha o Logitech G HUB instalado e feche-o pela bandeja do Windows.** O Wheel App usa um driver da Logitech para colocar o G920 em modo PC. Os jogos também dependem dos drivers e de uma DLL da Logitech para o force feedback.
2. Conecte o volante à alimentação e à porta USB. Execute o instalador do Wheel App ou [compile o projeto](#como-compilar) e abra o aplicativo.
3. Em **Volante**, confira se aparece **Conectado**. Gire o volante e pressione cada pedal para conferir as leituras em tempo real. Ao reconectar o cabo USB, o aplicativo volta a colocar o volante em modo PC.
4. Ajuste a **Rotação** (40° a 900°) e a **Força do volante** (0 a 100%) do perfil ativo.

Ao fechar a janela, os atalhos continuam funcionando em segundo plano. Para encerrar o aplicativo, clique com o botão direito no ícone da bandeja e selecione **Sair**.

## Perfis por jogo

1. Abra **Perfis → Novo perfil → Escolher jogo instalado**.
2. Selecione o jogo e confira os executáveis. Escolha o processo que fica aberto durante a corrida, que pode ser diferente do inicializador.
3. Selecione **Criar perfil para este jogo** e clique em **Criar perfil**. Para aproveitar as configurações de outro perfil, selecione o perfil existente e clique em **Vincular jogo**.
4. Configure o volante e os botões. Quando o executável vinculado ganhar o foco, o aplicativo ativará o perfil. Ao mudar para uma janela sem vínculo, o perfil atual continuará ativo. O menu no canto superior direito permite trocar de perfil manualmente.

**O jogo não apareceu?** Clique em **Buscar novamente**. A busca lê os manifestos locais da Steam e da Epic Games e verifica pastas comuns de jogos em discos fixos. As capas podem vir do cache da Steam. A busca não inicia os jogos e pode deixar de encontrar instalações em pastas personalizadas.

Para configurar o perfil manualmente, abra **Perfis → Novo perfil**, digite um nome e clique em **Criar perfil manual**. Em **Editar executáveis**, informe os nomes separados por vírgulas, como `race.exe, race64.exe`. Consulte a aba **Detalhes** do Gerenciador de Tarefas do Windows. Inclua a extensão `.exe` e omita o caminho da pasta.

## Atalhos nos botões

Para atribuir uma tecla a um botão, clique nele no desenho da tela **Volante**. Selecione **Clique para gravar**, pressione e solte uma tecla ou um atalho como **Ctrl + K** e clique em **Concluir**. Também é possível escolher uma tecla na lista em **Botões → Individuais**.

### Exemplo — usar A + B para o limitador de velocidade nos boxes

1. No jogo, atribua **P** ao limitador. Remova as ações associadas diretamente a **A** e **B** se quiser usar apenas os atalhos configurados no Wheel App.
2. Abra **Botões → Combinações → Nova combinação**. Selecione **A** e **B** no desenho ou pressione os dois juntos no volante.
3. Grave **P** e clique em **Salvar combinação**. O aplicativo mantém **P** pressionado enquanto os dois botões estiverem pressionados. Ao soltar qualquer um deles, o aplicativo solta **P**.

**Bloquear as funções individuais** suspende os atalhos individuais do Wheel App durante a combinação. O jogo continua recebendo os botões originais do volante. Ative **Exigir toque simultâneo** para limitar o intervalo entre os toques. Deixe a opção desativada para poder segurar um botão e tocar em outro quando quiser.

## Teste dos pedais

Abra **Pedais** e pressione cada pedal até o fim. Compare a leitura atual com o valor máximo registrado desde a abertura da tela. Solte os pedais e clique em **Zerar máximos** para repetir o teste. Isso limpa os máximos registrados sem alterar a calibração.

## Solução de problemas

| Sintoma | O que verificar |
| --- | --- |
| A rotação ou a força mudou sozinha | Feche o G HUB pela bandeja e confira o perfil ativo. |
| Um botão aciona duas funções | Remova a atribuição original do volante no jogo e associe a função à tecla enviada pelo aplicativo. |
| Os atalhos não funcionam | Conclua a edição e volte ao jogo. O envio de teclas fica pausado enquanto o editor de atalhos está em foco. Se o jogo estiver aberto como administrador, o aplicativo também precisa dessa permissão. |
| O perfil errado continua ativo | Confira o nome do processo do jogo no Gerenciador de Tarefas e atualize **Editar executáveis**. |

## Compatibilidade

Em um G920 físico (rev. 96.04), com o G HUB fechado, foram validados direção, pedais, botões, combinações, rotação, força e reconexão USB. Ainda falta verificar o câmbio H e o force feedback dentro de um jogo. O Wheel App não oferece volante virtual, curvas de sensibilidade personalizadas nem pedais combinados.

## Como compilar

No Windows, instale Node.js com npm, Rust com a cadeia de ferramentas MSVC, Visual Studio Build Tools com **Desenvolvimento para desktop com C++** e o WebView2 Runtime. Na raiz do repositório, execute

```powershell
npm ci
npm run tauri dev
```

Para gerar o executável e o instalador do Windows, use `npm run tauri build`. O executável fica em `target/release/wheel-app.exe` e o instalador NSIS em `target/release/bundle/nsis/`.

| Comando | Função |
| --- | --- |
| `npm run dev` | Abre a interface para testes no navegador com dados simulados. Experimente `mockInput(['a', 'b'], ['1'])` no console. |
| `npm run build` | Verifica Svelte e TypeScript e compila a interface. |
| `cargo test --workspace -- --skip windows_receives_the_key` | Executa os testes em Rust sem enviar uma tecla real ao Windows. |
| `npm test` | Executa os testes em Rust, incluindo um que envia **F24** ao Windows. |
| `cargo run -p wheel-device --example probe` | Lê a rotação e a força do volante conectado. |

## Estrutura do projeto

- [crates/core](crates/core) gerencia combinações e perfis sem depender do Windows ou do hardware.
- [crates/device](crates/device) interpreta os dados do G920, aplica os ajustes e troca o modo do dispositivo.
- [src-tauri](src-tauri) cuida do envio de teclas no Windows, da busca de jogos, do armazenamento de perfis e da bandeja.
- [src](src) contém a interface em Svelte, o estado compartilhado e o desenho interativo do volante.

Para adicionar outro dispositivo, comece pela lista de controles e pelo decodificador de dados em `crates/device`. Os identificadores incluem o prefixo do dispositivo, como `g920/a`. Para usar vários dispositivos ao mesmo tempo, também será preciso adaptar `runtime.rs` para abrir todos eles e atualizar a ilustração e as etiquetas dos controles.
