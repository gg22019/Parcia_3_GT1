#[derive(Debug, Clone)]
struct Vuelo {
    id: String,
    altitud: u32, // Este será nuestra clave (key)
}

/*
FASE 1: ANÁLISIS DE SEGURIDAD Y PROPIEDAD

¿Por qué usamos Box<Nodo>?

Un árbol es una estructura recursiva: cada Nodo puede tener un hijo izquierdo
y un hijo derecho, y cada hijo también es otro Nodo.

Si escribiéramos esto directamente:

struct Nodo {
    vuelo: Vuelo,
    izquierdo: Option<Nodo>,
    derecho: Option<Nodo>,
}

Box<Nodo> guarda el Nodo real en el heap y dentro de la estructura solo deja un
puntero de tamaño conocido. De esta forma Rust sí puede saber cuánto ocupa Nodo
en memoria al compilar.

 */
struct Nodo {
    vuelo: Vuelo,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Self {
        Nodo {
            vuelo,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// --- UTILIDADES DE BALANCEO (NO MODIFICAR) ---

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    /*
    Documentación de memoria y ownership con Option::take():

    y.izquierdo es un Option<Box<Nodo>>.
    Cuando hacemos y.izquierdo.take(), Rust mueve el valor que estaba dentro
    de y.izquierdo y deja None en su lugar.

    Esto es seguro porque:
    1. No se clona el nodo.
    2. No quedan dos dueños del mismo Box<Nodo>.
    3. Rust evita referencias colgantes porque el ownership se transfiere.
    4. El árbol se reorganiza moviendo punteros, no copiando nodos completos.

    En esta rotación:
     - y es el nodo desbalanceado.
    - x será su hijo izquierdo.
    - El subárbol derecho de x pasa a ser el hijo izquierdo de y.
    - Luego y pasa a ser hijo derecho de x.
     */

    let mut x = y.izquierdo.take().expect("Error de radar");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    /*
    Documentación de memoria y ownership con Option::take():

    x.derecho.take() mueve el hijo derecho fuera de x y deja None.
    Esto permite modificar la estructura del árbol sin violar las reglas de
    ownership de Rust.

    Rust no permite tener dos propietarios del mismo nodo. Por eso usamos take():
    movemos temporalmente el Box<Nodo>, reorganizamos los enlaces y luego
    devolvemos el nuevo nodo raíz de la rotación.

    En esta rotación:
    - x es el nodo desbalanceado.
    - y será su hijo derecho.
    - El subárbol izquierdo de y pasa a ser el hijo derecho de x.
    - Luego x pasa a ser hijo izquierdo de y.
    */

    let mut y = x.derecho.take().expect("Error de radar");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// --- FUNCIÓN DE INSERCIÓN ---

fn insertar(nodo_opt: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    let altitud = vuelo.altitud;

    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(vuelo)),
        Some(n) => n,
    };

    if altitud < nodo.vuelo.altitud {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), vuelo));
    } else if altitud > nodo.vuelo.altitud {
        nodo.derecho = Some(insertar(nodo.derecho.take(), vuelo));
    } else {
        return nodo;
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso Izquierda-Izquierda
    if balance > 1 && altitud < nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        return rotar_derecha(nodo);
    }

    // Caso Derecha-Derecha: rotacion simple
    if balance < -1 {
        let nodo_derecho_altitud = nodo.derecho.as_ref().unwrap().vuelo.altitud;
        if altitud > nodo_derecho_altitud {
            return rotar_izquierda(nodo);
        }
    }

    // Caso Izquierda-Derecha: rotacion doble izquierda
    if balance > 1 && altitud > nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }

    // Caso Derecha-Izquierda: rotacion doble derecha-i
    if balance < -1 && altitud < nodo.derecho.as_ref().unwrap().vuelo.altitud {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }

    nodo
}




// FASE 2: Localización de vuelos
fn buscar_vuelo(nodo: &Option<Box<Nodo>>, altitud: u32) -> Option<&Vuelo> {
    match nodo {
        None => None,
        Some(actual) => {
            if altitud < actual.vuelo.altitud {
                buscar_vuelo(&actual.izquierdo, altitud)
            } else if altitud > actual.vuelo.altitud {
                buscar_vuelo(&actual.derecho, altitud)
            } else {
                Some(&actual.vuelo)
            }
        }
    }
}

// Busca el vuelo con mayor altitud dentro de un subárbol.
// Se usa para encontrar el predecesor in-order.
fn obtener_predecesor(nodo: &Box<Nodo>) -> Vuelo {
    match &nodo.derecho {
        Some(derecho) => obtener_predecesor(derecho),
        None => nodo.vuelo.clone(),
    }
}

// Rebalancea un nodo después de una eliminación.
// Primero actualiza la altura y luego aplica la rotación necesaria.
fn rebalancear_despues_eliminar(mut nodo: Box<Nodo>) -> Box<Nodo> {
    actualizar_altura(&mut nodo);

    let balance = obtener_balance(&nodo);

    // Caso Izquierda-Izquierda
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
        return rotar_derecha(nodo);
    }

    // Caso Izquierda-Derecha
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }

    // Caso Derecha-Derecha
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
        return rotar_izquierda(nodo);
    }

    // Caso Derecha-Izquierda
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }

    nodo
}

fn eliminar_vuelo(nodo_opt: Option<Box<Nodo>>, altitud: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None,
        Some(n) => n,
    };

    if altitud < nodo.vuelo.altitud {
        nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), altitud);
        return Some(rebalancear_despues_eliminar(nodo));
    }

    if altitud > nodo.vuelo.altitud {
        nodo.derecho = eliminar_vuelo(nodo.derecho.take(), altitud);
        return Some(rebalancear_despues_eliminar(nodo));
    }

    // Si llegamos aquí, encontramos el vuelo que debe aterrizar.

    // Caso 1: nodo sin hijos
    if nodo.izquierdo.is_none() && nodo.derecho.is_none() {
        return None;
    }

    // Caso 2: nodo con solo hijo derecho
    if nodo.izquierdo.is_none() {
        return nodo.derecho;
    }

    // Caso 3: nodo con solo hijo izquierdo
    if nodo.derecho.is_none() {
        return nodo.izquierdo;
    }
    // Caso 4: nodo con dos hijos.
    // Se usa el predecesor in-order: el mayor valor del subárbol izquierdo.
    let predecesor = obtener_predecesor(nodo.izquierdo.as_ref().unwrap());
    let altitud_predecesor = predecesor.altitud;

    nodo.vuelo = predecesor;
    nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), altitud_predecesor);

    Some(rebalancear_despues_eliminar(nodo))
}

// FASE 4: Alerta de colisión
// Opción B: encuentra el vuelo con menor altitud.
// En un árbol AVL, el menor valor siempre está en el extremo izquierdo.
// Esta operación es O(log n) porque el árbol permanece balanceado.
fn vuelo_menor_altitud(nodo: &Option<Box<Nodo>>) -> Option<&Vuelo> {
    match nodo {
        None => None,
        Some(actual) => {
            if actual.izquierdo.is_none() {
                Some(&actual.vuelo)
            } else {
                vuelo_menor_altitud(&actual.izquierdo)
            }
        }
    }
}


fn main() {
    let mut radar: Option<Box<Nodo>> = None;

    // Simulación de entrada de vuelos
    let datos = vec![
        ("AV123", 5000), ("UA456", 3000), ("IB101", 2000),
        ("AF999", 4000), ("TA222", 3500), ("AM777", 6000),
    ];

    for (id, alt) in datos {
        let v = Vuelo { id: id.to_string(), altitud: alt };
        radar = Some(insertar(radar.take(), v));
    }

    println!("--- Radar de Control Aéreo (AVL) ---");
    // Aquí el estudiante debe invocar sus funciones de búsqueda y eliminación
    let altitud_buscada = 3500;

    match buscar_vuelo(&radar, altitud_buscada) {
        Some(vuelo) => {
            println!(
                "Vuelo encontrado: ID {}, altitud {} pies",
                vuelo.id, vuelo.altitud
            );
        }
        None => {
            println!(
                "No se encontró ningún vuelo a {} pies",
                altitud_buscada
            );
        }
    }

    let altitud_aterrizaje = 4000;
    radar = eliminar_vuelo(radar.take(), altitud_aterrizaje);

    println!(
        "Vuelo a {} pies removido del radar por aterrizaje.",
        altitud_aterrizaje
    );

    match vuelo_menor_altitud(&radar) {
        Some(vuelo) => {
            println!(
                "Vuelo de emergencia detectado: ID {}, altitud {} pies",
                vuelo.id, vuelo.altitud
            );
        }
        None => {
            println!("No hay vuelos activos en el radar.");
        }
    }
    

}
