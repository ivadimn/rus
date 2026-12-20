use std::{io::{BufRead, BufReader, Write}, net::{TcpListener, TcpStream}};

pub struct Server {
    bind_addr: String,

}

// сервер должен привязать к прослушиванию ip адрес вызвать TcpListener::bind
// затем начать прослушивание порта и полчение вхлдящих соединений
// listener.incoming()
// при получение соединения возвращается TcpStream куда можно писать и откуда можно читать
impl Server {
    pub fn new(bind_addr: &str) -> Self {
        Self { bind_addr: bind_addr.to_string() }
    }

    //запускаем сервер 
    pub fn start(&self) -> Result<(), std::io::Error> {
        //привязываем IP адрес и порт для прослушиания входящих соединений
        let listener = TcpListener::bind(&self.bind_addr)?;
        println!("Сервер запущен на {} ...", self.bind_addr);
        //ожидаем входящие соединения
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    println!("Получено соединение с адреса {:?}", stream.local_addr());
                    //запускаем обработку соединения
                    self.handle_client(stream);
                },
                Err(e) => return Err(e)
            }
        }
        Ok(())
    }

    //обрабатываем запросы клиента
    fn handle_client(&self, stream: TcpStream) -> Result<(), std::io::Error> {
        let mut writer = stream.try_clone()?;
        let mut reader = BufReader::new(stream);

        //посылаем приветствие
        let _ = writer.write_all(b"Welcom to server\n")?;
        let _ = writer.flush();

        //готовим буфер для полученного запроса
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => {
                    println!("Клиент закрыл соединение.");
                    break;
                },
                Ok(_) => {
                    println!("Получили команду: {}", line);
                    //посылаем приветствие
                    let _ = writer.write_all("Получили и обработали команду\n".to_string().as_bytes())?;
                    let _ = writer.flush();

                }
                Err(e) => {
                    println!("Ошибка при получении данных: {}", e);
                    return Err(e);
                }
                
            }
        }
                
        Ok(())
    }
}