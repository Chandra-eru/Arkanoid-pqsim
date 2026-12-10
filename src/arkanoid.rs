// ||
use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType};
//ææææææææææææææææææææææææææææææææææææææææææææææææææææææææ

struct Player{//pontuação e as porras dos caralhjos
    pontuação: u32, //lembrar de fazer um negocio que salva a maior pontuação
    vidas: usize,
    fases: u32,
}
//separar as coisitas né paê
//********************************************************
struct Navezinha{//aquela treco para rebater mover para esquerda ou para direito e upar 
    posicaox: usize,
    velocidade: f64, //pensa na pora de um treco carteziano
    estado: usize,//para poderzinhos e os caralho
}
impl Navezinha  {//"metodos" pra struct lembrar do self e tal coisas
    fn mover_d(&mut self, tecla:bool){//vai ter fazer tipo um malabarismo tgld
        self.posicaox += 1;
    } 
    fn atualizar_x(&mut self, nova_posicao:usize){
        self.posicaox = nova_posicao;
    }
}
//gradezinha de blocos que fica lá em cima
//********************************************************
struct Blocos{
    resist: u32,
    posx:usize,
    posy:usize,
}
struct Grade{
    num_bloco:u32,
    blocos:Vec<Blocos>,
}
// Uma tentativa de interface.
//*************************************************************
fn tuitui() ->io::Result<()>{//só para não me perder/ isso aq é para rodar no main
    ratatui::run(app)//sim tudo isso é funcionamente juntos são 3 coisa sque trabalham juntas 
}
fn app(terminal: &mut DefaultTerminal) ->io::Result<()>{//isso aq é oq realmente roda e mantém a interface
    loop {
        terminal.draw(render)?;
        if let Event::Key(key) = event::read()?{
            if key.code == KeyCode::Char('q'){
                break Ok(());
            }
        }
    }
}
fn render(frame: &mut Frame){// isso é oq tá dentro da interface
    let vertical = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
    let horizontal = Layout::horizontal([Constraint::Percentage(33); 3]).spacing(1);
    let [top, main] = frame.area().layout(&vertical);
    let [left, middle, right] = main.layout(&horizontal);

    let title = Line::from_iter([
            Span::from("BLOCKSSS, eu espero"),
            Span::from("Se tudo der certo q é para quitar"),
        ]);
    frame.render_widget(title.centered(), top);


}

//mover com os trequinhos, ou os bloco de cima? e melhor aprender o ratatatui 
fn main() {// Primeiro fazer uma tela q se atualiza com os comandoshhh
    println!("FOI CARALHO!!!!");
        let mut nave = Navezinha{
            posicaox: 5,    // Pra mover para direita precisa meio que mover o Y do plano catersiano
            velocidade: 0.0,// isso é meio comico não?
            estado: 0,      // Mesma energia do vire para a direita para virar para a esquerda
        };
        let mut tela = Tela{ //ok tô pegando a visão
            pixel: [['.';10];10],
        };
    tuitui();
}
// Treco pra ler coisinhas gerais/ tá funcionando os treco nicee
//*************************************************************
fn ler_entrada()->String {
    let mut entrada:String = String::new();
    io::stdin().read_line(&mut entrada)
        .expect("Tristezas");
    entrada = entrada.trim().to_string();//tirar o \n
entrada
}
// Converter+coisintas/ tá funcionando os trecos
//*************************************************************
fn conversor_num(entrada:&String) ->u32{//tá meio quebradinho mas tá okayzinho  eu acho 
    let num:u32 = entrada.parse()
        .expect("aaaaaaaaaaaaaaaah"); 
    num 
}