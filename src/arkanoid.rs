use std::io;
use ratatui::{DefaultTerminal, Frame};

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

struct Tela {
    pixel:[[char; 10]; 10],
}
impl Tela{// um desenha outro atualiza os pixel e outro vai tomar no cu
     fn mostr_tela(&self){
        for i in (0..10){
            for j in (0..10){
                print!(" {}", self.pixel[i][j]);
            }
            println!("");
        }
        for i in 1..16{
            println!("");
        }
    } 
    fn atualizar_pxl(&mut self, posicao:usize, new_posicao:usize){//posicao antiga e depois nova 
        self.pixel[9][posicao] ='.';
        self.pixel[9][new_posicao] ='X';
    }
}       

//structs em cima e funções embaixo quero eu 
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
            let mut tecla:bool = true;
            let mut teste:String = String::new();

        match teste{
            treco,
            treco2,
            trecos3,
        }
        tela.atualizar_pxl(nave.posicaox, 0);
        nave.atualizar_x(0);//bem isso tem vários jeitos de fazer 
        tela.mostr_tela();
        println!("{}", nave.posicaox);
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








//*************************************************************
// coisasa para a interface eu acho
fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()>{
    loop{
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press(){
            break Ok(())
        }
    }
}
fn render(frame: &mut Frame){
    frame.render_widget("FOIIIII CARALHOOO", frame.area());
}
// tipo     /cabeçario/    coisas de pontunação e coisas 
//          /corpo   /      bolinhas e coisas 
//          /baixo   /
//                      quadrado de fazer coisas 
// a parte de baixo funciona como um vetor que pode ser mudando de um treco para o outro hhhhh