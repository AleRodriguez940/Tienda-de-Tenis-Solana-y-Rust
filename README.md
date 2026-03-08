# Mi proyecto trata sobre una tienda de tenis.
Lo desarrolle en Rust utilizando el fremework de Anchor.

Mi programa permite crear y administrar una colección de tenis almacenada en blockchain.

# Lo que el sistema permite realizar es:
-Agregra nuevos tenis.
-Eliminarlos.
-Modificar el precio.
-Cambiar la disponibilidad.
-Simulación de una compra.

# Se incluyen varias funciones 
como lo son:
1. crearColeccion
   -Se crea una nueva colección de tenis en la blockchain.
   Inicializando una cuenta Coleccion, guarda el propietario de la coleccio
   y se inicia el vector de tenis como vacío.
   
2. agregarTenis
   -Permite agregar tenis a la colección
   Primero verifica que el propietario sea el que ejecute la instrucción, luego deja crear el tenis
   por medio del mini formulario, se agrega al vector de tenis y este se marca como disponible
   de manera automática.

3. eliminarTenis
   -Se elimina algun tenis ya existente.
   Se busca por nombre del tenis, lo elimina del vector y si no existe genera un error.
   
4. verTenis
   -Lo que permite es visualiar todos los tenis registrados.
   Este imprime en los logs la lista de los tenis registrados.
   
5. alternarDisponibilidad
   -Este permite cambiar el estado de disponibilidad de algún tenis.
   Cambia el estado de disponibilidad de true a false o viceversa,
   para así permitir marcar los tenis como disponibles o no disponibles.
   
6. cambiarPrecio
   -Nos permite cambiar el precio de algun tenis.
   Se busca el tenis por el nombre y se cambia al precio que se introduzca.
   
7. comprarTenis
   -Aquí se simula una compra de unos tenis.
   Se verifica si el tenis está disponible, y una vez comprado lo marca como no disponible,
   y si ya fue comprado muestra el mensaje de que ya fue comprado.
   
8. cotarDisponibles
   -Se cuentan cuántos tenis están disponibles.
   Se recorre el vector de los tenis, contando los tenis que tenga la disponibilidad en true
   y se muestra el resultado en los logs.

Esto es lo que hace mi proyecto :D
