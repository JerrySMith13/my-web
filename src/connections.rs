use std::{collections::VecDeque, sync::{RwLock, Arc, PoisonError}};
use tokio::task::JoinHandle;

type ReqResult = Result<(), hyper::Error>;
type Connection = JoinHandle<ReqResult>;
type ThreadVec = Arc<RwLock<VecDeque<Connection>>>;


pub enum ConnErr{
    PoisonErr
}

impl From<PoisonError<std::sync::RwLockWriteGuard<'_, VecDeque<tokio::task::JoinHandle<Result<(), hyper::Error>>>>>> for ConnErr{
    fn from(_: PoisonError<std::sync::RwLockWriteGuard<'_, VecDeque<tokio::task::JoinHandle<Result<(), hyper::Error>>>>>) -> ConnErr{
        ConnErr::PoisonErr
    }
}

pub struct ConnTracker{
    all_conns: ThreadVec,
    err_buf: ThreadVec,
    shutdown_signal: bool
}


impl ConnTracker{
    pub fn new() -> Self{
        return Self { 
            all_conns: ThreadVec::new(RwLock::new(VecDeque::new())), 
            err_buf: ThreadVec::new(RwLock::new(VecDeque::new())), 
            shutdown_signal: false
        };
    }

    pub fn add_conn(&mut self, conn: Connection) -> Result<(), ConnErr>{
        self.all_conns.write()?.push_back(conn);
        Ok(())
    }

    fn poll_conns(){
        
    }

    pub fn init(){

    }
}